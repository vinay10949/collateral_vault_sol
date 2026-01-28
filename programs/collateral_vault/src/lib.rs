use anchor_lang::prelude::*;

declare_id!("39b4jgkYnAWHESMJWfNX2NK9fERimoTeUxmFKnZtPatx");

#[program]
pub mod collateral_vault {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
