pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("6bGYSViKfBh49fH7MFkHgp1yZtLNRf5q75LVJAYyciSb");

#[program]
pub mod amm {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
        seed: u64,
        authority: Option<Pubkey>,
        fee: u16,
    ) -> Result<()> {
        ctx.accounts.initialize_amm(authority, &ctx.bumps, fee)
    }

    pub fn deposit(
        ctx: Context<Deposit>,
        seed: u64,
        lp_amount: u64,
        max_x: u64,
        max_y: u64,
    ) -> Result<()> {
        ctx.accounts.deposit(lp_amount, max_x, max_y, seed)
    }

    pub fn withdraw(
        ctx: Context<Withdraw>,
        seed: u64,
        lp_amount: u64,
        min_x: u64,
        min_y: u64,
    ) -> Result<()> {
        ctx.accounts.withdraw(lp_amount, min_x, min_y, seed)
    }

    pub fn swap(
        ctx: Context<Swap>,
        seed: u64,
        amount: u64,
        is_x: bool,
        min: u64,
    ) -> Result<()> {
        ctx.accounts.swap(amount, is_x, min, seed)
    }
}
