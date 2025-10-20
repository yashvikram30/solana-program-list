use anchor_lang::prelude::*;
use constant_product_curve::CurveError;

#[error_code]
pub enum AmmError {
    #[msg("Invalid Amount")]
    InvalidAmount,
    #[msg("Pool is locked")]
    LockedPool,
    #[msg("Slippage exceeded")]
    SlippageExceeded,
    #[msg("Invalid precision.")]
    InvalidPrecision,
    #[msg("Curve Error.")]
    CurveError,
    #[msg("Swap Error.")]
    SwapError,
}

