use anchor_lang::prelude::*;
use anchor_spl::{associated_token::AssociatedToken, token_interface::{transfer_checked, Burn, Mint, TokenAccount, TokenInterface, TransferChecked, burn}};
use constant_product_curve::ConstantProduct;

use crate::{error::AmmError, Config};

#[derive(Accounts)]
#[instruction(seed:u64)]
pub struct Withdraw<'info> {

    #[account(mut)]
    pub provider: Signer<'info>, // provider: liquidity provider

    #[account(
        mint::token_program = token_program
    )]
    pub mint_x: Box<InterfaceAccount<'info, Mint>>,

    #[account(
        mint::token_program = token_program
    )]
    pub mint_y: Box<InterfaceAccount<'info, Mint>>,

    #[account(
        mut,
        seeds = [b"lp", config.key().as_ref()],
        bump = config.lp_bump,
        mint::token_program = token_program,
        mint::authority = config,
        mint::decimals = 6
    )]
    pub mint_lp: Box<InterfaceAccount<'info, Mint>>,

    #[account(
        mut,
        associated_token::mint = mint_x,
        associated_token::authority = config,
        associated_token::token_program = token_program
    )]
    pub vault_x: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        mut,
        associated_token::mint = mint_y,
        associated_token::authority = config,
        associated_token::token_program = token_program
    )]
    pub vault_y: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        seeds = [b"config", seed.to_le_bytes().as_ref()],
        bump = config.config_bump
    )]
    pub config: Account<'info, Config>,

    #[account(
        mut,
        associated_token::mint = mint_x,
        associated_token::authority = provider,
        associated_token::token_program = token_program
    )]
    pub provider_x: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        mut,
        associated_token::mint = mint_y,
        associated_token::authority = provider,
        associated_token::token_program = token_program
    )]
    pub provider_y: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        mut,
        associated_token::mint = mint_lp,
        associated_token::authority = provider,
        associated_token::token_program = token_program
    )]
    pub provider_lp: Box<InterfaceAccount<'info, TokenAccount>>,

    pub token_program : Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

impl <'info> Withdraw <'info> {

    pub fn withdraw(&mut self, lp_amount: u64, min_x: u64, min_y: u64, seed:u64) -> Result<()>{

        require!(lp_amount > 0, AmmError::InvalidAmount);
        require!(lp_amount <= self.provider_lp.amount, AmmError::InvalidAmount);        require!(self.config.locked == false, AmmError::LockedPool);

        let amounts = ConstantProduct::xy_withdraw_amounts_from_l(
            self.vault_x.amount, 
            self.vault_y.amount, 
            self.mint_lp.supply, 
            lp_amount, 
            6
        ).map_err(|_| AmmError::InvalidPrecision)?;
        
        require!(amounts.x >= min_x && amounts.y >= min_y, AmmError::SlippageExceeded);
        
        self.withdraw_token(true, amounts.x, seed)?;
        self.withdraw_token(false, amounts.y, seed)?;

        self.burn_lp(lp_amount)?;
        Ok(())
    }

    pub fn withdraw_token(&mut self, is_x:bool, token_amount:u64, seed:u64) -> Result<()>{

        let (from, to) = match is_x {
            true => (
                self.vault_x.to_account_info(),
                self.provider_x.to_account_info(),
            ),
            false => (
                self.vault_y.to_account_info(),
                self.provider_y.to_account_info()
            )
        };

        let binding = seed.to_le_bytes();
        
        let seeds = &[
            b"config",
            binding.as_ref(),
            &[self.config.config_bump]
        ];

        let signer_seeds = &[&seeds[..]];

        let (mint,decimals) = match is_x {
            true => (self.mint_x.to_account_info(), self.mint_x.decimals),
            false => (self.mint_y.to_account_info(), self.mint_y.decimals)
        };

        let program = self.token_program.to_account_info();
        let accounts = TransferChecked{
            from,
            mint,
            to,
            authority: self.config.to_account_info(),
        };

        let ctx = CpiContext::new_with_signer(program, accounts, signer_seeds);

        transfer_checked(ctx, token_amount, decimals)?;

        Ok(())
    }

    pub fn burn_lp (&mut self, lp_amount: u64) -> Result<()>{

        let program = self.token_program.to_account_info();
        let accounts = Burn{
            mint: self.mint_lp.to_account_info(),
            from: self.provider_lp.to_account_info(),
            authority: self.provider.to_account_info()
        };

        let ctx = CpiContext::new(program, accounts);
        burn(ctx, lp_amount)?;
        Ok(())
    }
}