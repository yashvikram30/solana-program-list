use anchor_lang::prelude::*;
use anchor_spl::{token_interface::{Mint, TokenInterface, TokenAccount}, associated_token::AssociatedToken};
use crate::Config;

// this instruction is for the initializer (whoever starts the amm pool and sets the rule)
/*
    accounts required:
    - initializer (signer)
    - mint_x
    - mint_y
    - mint_lp
    - config
    - system_program
    - token_program
    - associated_token_program
*/

#[derive(Accounts)]
#[instruction(seed:u64)]
pub struct Initialize<'info>{

    #[account(mut)]
    pub initializer: Signer<'info>,

    #[account(
        mint::token_program = token_program
    )]
    pub mint_x: InterfaceAccount<'info, Mint>,

    #[account(
        mint::token_program = token_program
    )]
    pub mint_y: InterfaceAccount<'info, Mint>,

    #[account(  // since this is a spl account, anchor will automatically handle the space allocation here
        init,
        payer = initializer, 
        seeds = [b"lp",config.key().as_ref()],
        bump,
        mint::decimals = 6,
        mint::authority = config,
        mint::token_program = token_program
    )]
    pub mint_lp: InterfaceAccount<'info,Mint>, // lp tokens to be given to the users

    #[account(
        init,
        payer = initializer,
        space = 8 + Config::INIT_SPACE,
        seeds = [b"config", seed.to_le_bytes().as_ref()],
        bump
    )]
    pub config: Account<'info, Config>, // unique config account which controls each unique amm pool

    #[account(
        init, 
        payer = initializer,
        associated_token::authority = config,
        associated_token::mint = mint_x,
        associated_token::token_program = token_program
    )]
    pub vault_x: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init, 
        payer = initializer,
        associated_token::authority = config,
        associated_token::mint = mint_y,
        associated_token::token_program = token_program
    )]
    pub vault_y: InterfaceAccount<'info, TokenAccount>, // associated token account to store mint_y, notice, we do not need to provide seeds when we initialize atas

    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}

impl <'info> Initialize <'info> {

    pub fn initialize_amm(&mut self, authority: Option<Pubkey>, bump: &InitializeBumps, fee:u16) -> Result<()> {

        self.config.set_inner(Config { 
            authority , 
            mint_x: self.mint_x.key(), 
            mint_y: self.mint_y.key(), 
            locked: false, 
            fee,
            config_bump: bump.config, 
            lp_bump: bump.mint_lp
        });

        Ok(())
    }
}

/*
    Account: used for custom program-defined types, these are stored in accounts and deserialized by your program
    InterfaceAccount: used for SPL token standard types, types that follow a standard interface and could have multiple implementations
*/