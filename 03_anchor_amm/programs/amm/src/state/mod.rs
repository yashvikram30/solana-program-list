use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Config{
    pub authority: Option<Pubkey>,
    pub mint_x: Pubkey,
    pub mint_y: Pubkey,
    pub locked: bool,
    pub fee: u16,
    pub config_bump: u8,
    pub lp_bump: u8,
}


/*
- authority: Option<Pubkey> - The account that has administrative control over the pool. It's optional (Option) because:

When Some(pubkey), that account can modify pool parameters, pause trading, etc.
When None, the pool becomes "unlocked" or decentralized - no single entity can control it

- mint_x: Pubkey & mint_y: Pubkey - The two token mints that make up the trading pair. For example, if this is a SOL/USDC pool, one would be the SOL mint and the other the USDC mint.

- locked: bool - A safety mechanism that can pause all trading activity. When true, swaps are disabled but liquidity operations might still work.

- config_bump: u8 & lp_bump: u8 - These store the "bump seeds" used to generate PDAs for the config account itself and the LP (liquidity provider) token mint. Storing these saves computation on subsequent operations since you don't need to derive them again.

Note: The config PDA is now derived using deterministic seeds based on mint_x and mint_y keys, eliminating the need to store a seed on-chain.
*/