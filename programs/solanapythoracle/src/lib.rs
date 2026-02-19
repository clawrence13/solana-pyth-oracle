//! Solana_Pyth_Oracle
//! A (2, 3) Execute smart contract for solana-pyth-oracle
//! Generated for clawrence13

use anchor_lang::prelude::*;

#[program]
pub mod solanapythoracle {
    use super::*;

    pub fn initialize(
        ctx: Context<Initialize>,
    ) -> Result<()> {
        let state = &mut ctx.accounts.state;
        state.owner = ctx.accounts.owner.key();
        state.count = 0;
        Ok(())
    }

    pub fn execute(
        ctx: Context<Execute>,
        value: u64,
    ) -> Result<()> {
        let state = &mut ctx.accounts.state;
        state.count += value;
        msg!("{}: {}", "execute", value);
        Ok(())
    }
}

#[account]
pub struct State {
    pub owner: Pubkey,
    pub count: u64,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + 32 + 8,
    )]
    pub state: Account<'info, State>,
    #[account(mut)]
    pub owner: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Execute<'info> {
    #[account(mut)]
    pub state: Account<'info, State>,
}
