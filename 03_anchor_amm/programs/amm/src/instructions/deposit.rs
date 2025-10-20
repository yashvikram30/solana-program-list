use anchor_lang::prelude::*;
use anchor_spl::{associated_token::AssociatedToken, token::{mint_to, MintTo}, token_interface::{transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked}};
use constant_product_curve::ConstantProduct;

use crate::{error::AmmError, Config};

/*
    accounts required:
    - provider
    - mint_x
    - mint_y
    - mint_lp
    - config
    - vault_x
    - vault_y
    - provider_x
    - provider_y
    - 
    - token_program
    - associated_token_program
*/
#[derive(Accounts)]
#[instruction(seed:u64)]
pub struct Deposit <'info>{

    #[account(mut)]
    pub provider: Signer<'info>,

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
        bump = config.lp_bump
    )]
    pub mint_lp: InterfaceAccount<'info, Mint>,

    #[account(
        seeds = [b"config",seed.to_le_bytes().as_ref()],
        bump = config.config_bump
    )]
    pub config: Account<'info, Config>,

    #[account(
        mut,
        associated_token::mint = mint_x,
        associated_token::token_program = token_program,
        associated_token::authority = config,
    )]
    pub vault_x: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_y,
        associated_token::token_program = token_program,
        associated_token::authority = config,
    )]
    pub vault_y: InterfaceAccount<'info, TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_x,
        associated_token::authority = provider,
    )]
    pub provider_x: InterfaceAccount<'info,TokenAccount>,

    #[account(
        mut,
        associated_token::mint = mint_y,
        associated_token::authority = provider,
    )]
    pub provider_y: InterfaceAccount<'info,TokenAccount>,

    #[account(
        init_if_needed,
        payer = provider,
        associated_token::mint = mint_lp,
        associated_token::authority = provider,
    )]
    pub provider_lp: InterfaceAccount<'info,TokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program : Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

impl <'info> Deposit <'info> {

    // amount: provider desired lp token amount
    // here provider are basically DEPOSITING X AND Y TOKENS TO PROVIDE LIQUIDITY and quote their amount of lp tokens
    
    pub fn deposit(&mut self, lp_amount: u64, max_x: u64, max_y: u64, seed:u64) -> Result<()>{

        /*
            Steps: (1) Check edge cases: Amm should not be locked, and amount should be greater than 0
                   (2) Calculate the amount of x,y that provider needs to deposit
                   (3) Call the deposit_tokens and mint_lp_tokens functions to perform the core actions
         */
        require!(lp_amount>0,AmmError::InvalidAmount);
        require!(self.config.locked == false, AmmError::LockedPool);

        let new_pool = self.mint_lp.supply == 0 && self.vault_x.amount == 0 && self.vault_y.amount == 0;
        let (x_amount,y_amount) = match new_pool {
            true => (
                max_x, max_y // in the pool is new/ initial stage, then x and y can be assigned as max_x and max_y
            ),
            false => {
                let amount = ConstantProduct::xy_deposit_amounts_from_l(
                    self.vault_x.amount,
                    self.vault_y.amount, 
                    self.mint_lp.supply, 
                    lp_amount, 
                    6)
                    .unwrap(); // this returns the value inside the Option<T> or Result<T,E>
                (amount.x, amount.y) // this would be returned in false case
            }
        };

        require!(x_amount <= max_x && y_amount <= max_y , AmmError::SlippageExceeded);
        self.deposit_tokens(true, x_amount)?;
        self.deposit_tokens(false, y_amount)?;
        self.mint_lp_tokens(lp_amount, seed)?;
        
        Ok(())
    }   

    // step:1 deposit x or y (respectively) to their vaults
    pub fn deposit_tokens(&mut self, is_x: bool, mint_amount: u64) -> Result<()>{

        let (from,to) = match is_x {
            true => (
                self.provider_x.to_account_info(),
                self.vault_x.to_account_info()
            ),
            false => (
                self.provider_y.to_account_info(),
                self.vault_y.to_account_info()
            )
        };

        let mint = match is_x {
            true => self.mint_x.to_account_info(),
            false => self.mint_y.to_account_info()
        };

        let program = self.token_program.to_account_info();
        let accounts = TransferChecked{
            from,
            mint,
            to,
            authority: self.provider.to_account_info()
        };

        let ctx = CpiContext::new(program, accounts);

        let decimals = match is_x {
            true => self.mint_x.decimals,
            false => self.mint_y.decimals
        };

        transfer_checked(ctx, mint_amount, decimals)?;

        Ok(())
    }

    // step:2 mint lp tokens and give to the provider
    pub fn mint_lp_tokens(&mut self, lp_amount: u64, seed: u64) -> Result<()>{

        let program = self.token_program.to_account_info();
        let accounts = MintTo{
            mint:self.mint_lp.to_account_info(),
            to: self.provider_lp.to_account_info(),
            authority:self.config.to_account_info()
        };

        // Sign using the config PDA (mint authority = config)
        let seed_bytes = seed.to_le_bytes();
        let seeds = &[
            b"config",
            seed_bytes.as_ref(),
            &[self.config.config_bump]
        ];

        let signer_seeds = &[&seeds[..]];

        let ctx = CpiContext::new_with_signer(program, accounts, signer_seeds);
        mint_to(ctx, lp_amount)?;

        Ok(())
    }
}