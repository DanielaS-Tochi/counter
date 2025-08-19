use anchor_lang::prelude::*;

declare_id!("2WtmJwYKmugCDFpZ1wifhVmw4zqnxx8sUAp8jGDifJfS");

#[program]
pub mod counter {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
