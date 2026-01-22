use anchor_lang::prelude::*;

declare_id!("6qg6FnAwoctCJM7PQXGqWHKW6rxFRVv7r4FTGdo3CyJC");

#[program]
pub mod solana_custom {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
