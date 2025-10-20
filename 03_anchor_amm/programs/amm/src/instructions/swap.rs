use anchor_lang::prelude::*;
use anchor_spl::{associated_token::AssociatedToken, token_interface::{Mint,TokenAccount, TokenInterface, transfer_checked, TransferChecked}};
use constant_product_curve::{ConstantProduct, LiquidityPair};

use crate::{error::AmmError, Config};

#[derive(Accounts)]
#[instruction(seed:u64)]
pub struct Swap <'info> {

    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mint::token_program = token_program
    )]
    pub mint_x: InterfaceAccount<'info, Mint>,

    #[account(
        mint::token_program = token_program
    )]
    pub mint_y: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        seeds = [b"lp", config.key().as_ref()],
        bump = config.lp_bump,
        mint::token_program = token_program,
        mint::authority = config,
        mint::decimals = 6
    )]
    pub mint_lp: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = mint_x,
        associated_token::authority = config,
        associated_token::token_program = token_program
    )]
    pub vault_x: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_y,
        associated_token::authority = config,
        associated_token::token_program = token_program
    )]
    pub vault_y: InterfaceAccount<'info, TokenAccount>,

    #[account(
        seeds = [b"config", seed.to_le_bytes().as_ref()],
        bump = config.config_bump
    )]
    pub config: Account<'info, Config>,

    #[account(
        mut,
        associated_token::mint = mint_x,
        associated_token::authority = user,
        associated_token::token_program = token_program
    )]
    pub user_x: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_y,
        associated_token::authority = user,
        associated_token::token_program = token_program
    )]
    pub user_y: InterfaceAccount<'info, TokenAccount>,

    pub token_program : Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,

}

impl <'info> Swap <'info> {

     pub fn swap(&mut self, amount: u64, is_x:bool , min:u64, seed:u64) -> Result<()>{
        // here min is the minimum amount of tokens the user expects in return, this helps us to prevent user from taking losses due to slippage
        
        require!(self.config.locked==false, AmmError::LockedPool);
        require!(amount>0, AmmError::InvalidAmount);

        // This creates a constant product curve (x × y = k)
        let mut curve = ConstantProduct::init(
            self.vault_x.amount, 
            self.vault_y.amount, 
            self.mint_lp.supply, 
            self.config.fee, 
            None
        ).map_err(|_| AmmError::CurveError)?;

        // Determines which token is being sold (X or Y)
        let pair = match is_x {
            true => LiquidityPair::X,
            false => LiquidityPair::Y
        };

        // Calculates the swap using the constant product formula, min parameter provides slippage protection
        let res = curve.swap(pair, amount, min).map_err(|_| AmmError::SwapError)?;

        require!(res.deposit != 0 && res.withdraw != 0, AmmError::InvalidAmount);

        // Transfers tokens from user to vault (what they're selling)
        self.deposit_tokens_being_sold(is_x, res.deposit)?;
        // Transfers tokens from vault to user (what they're buying)
        self.withdraw_tokens_being_bought(is_x, res.withdraw, seed)?;

        Ok(())
    }

    pub fn deposit_tokens_being_sold(&mut self, is_x:bool, token_amount: u64)->Result<()>{

        let (from,to) = match is_x{
            true => (self.user_x.to_account_info(), self.vault_x.to_account_info()),
            false => (self.user_y.to_account_info(), self.vault_y.to_account_info()),
        };

        let (mint, decimals) = match is_x {
            true => (self.mint_x.to_account_info(), self.mint_x.decimals),
            false => (self.mint_y.to_account_info(), self.mint_y.decimals)
        };

        let program = self.token_program.to_account_info();
        let accounts = TransferChecked{
            from,
            mint,
            to,
            authority: self.user.to_account_info()
        };

        let ctx = CpiContext::new(program, accounts);
        transfer_checked(ctx, token_amount, decimals)?;

        Ok(())
    }

    pub fn withdraw_tokens_being_bought(&mut self, is_x: bool, token_amount: u64, seed:u64) -> Result<()> {
        
        // If is_x is true (user sold X), they now buy/withdraw Y.
        // If is_x is false (user sold Y), they now buy/withdraw X.
        let (from, to) = match is_x {
            true => (self.vault_y.to_account_info(), self.user_y.to_account_info()),
            false => (self.vault_x.to_account_info(), self.user_x.to_account_info()),
        };
        
        let (mint, decimals) = match is_x {
            false => (self.mint_x.to_account_info(), self.mint_x.decimals),
            true => (self.mint_y.to_account_info(), self.mint_y.decimals)
        };

        let program = self.token_program.to_account_info();

        let accounts = TransferChecked {
            from,
            to,
            mint,
            authority: self.config.to_account_info(),
        };
       
        let seed_bytes = seed.to_le_bytes();
        let seeds = &[
            b"config",
            seed_bytes.as_ref(),
            &[self.config.config_bump]
        ];

        let signer_seeds = &[&seeds[..]];
    
        let ctx = CpiContext::new_with_signer(program, accounts, signer_seeds);
        transfer_checked(ctx, token_amount, decimals)?;
        Ok(())
    }
}