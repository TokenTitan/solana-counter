use anchor_lang::prelude::*;

declare_id!("iyeZiSBkiG8CJXNGdukLcrei8JyYiuxwcrMCxUqhYdk");

#[program]
pub mod solana_counter {

use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.counter.count = 0;
        ctx.accounts.counter.authority = ctx.accounts.signer.key();
        ctx.accounts.counter.bump = ctx.bumps.counter;
        msg!("Counter initialized");
        Ok(())
    }

    pub fn increment(ctx: Context<Incrememt>) -> Result<()> {
        ctx.accounts.counter.count += 1;
        Ok(())
    }

    pub fn donate(ctx: Context<Donate>) -> Result<()> {
        let cpi_ctx = CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            anchor_lang::system_program::Transfer {
                from: ctx.accounts.signer.to_account_info(),
                to: ctx.accounts.counter.to_account_info(),
            },
        );

        anchor_lang::system_program::transfer(cpi_ctx, 10_000_000)?;

        Ok(())
    }

    pub fn withdraw(ctx: Context<Withdraw>) -> Result<()> {
        let amount = 10_000_000;

        require!(
            ctx.accounts.counter.to_account_info().lamports() >= amount,
            CounterError::InsufficientFunds
        );

        **ctx.accounts.counter.to_account_info().try_borrow_mut_lamports()? -= amount;
        **ctx.accounts.authority.to_account_info().try_borrow_mut_lamports()? += amount;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init,
        payer = signer,
        space = 8 + Counter::INIT_SPACE,
        seeds = [b"counter", signer.key().as_ref()],
        bump
    )]
    pub counter: Account<'info, Counter>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Incrememt<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [b"counter", authority.key().as_ref()],
        bump = counter.bump,
        has_one = authority,
    )]
    pub counter: Account<'info, Counter>,
}

#[derive(Accounts)]
pub struct Donate<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"counter", signer.key().as_ref()],
        bump = counter.bump,
    )]
    pub counter: Account<'info, Counter>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [b"counter", authority.key().as_ref()],
        bump = counter.bump,
    )]
    pub counter: Account<'info, Counter>,

    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Counter {
    pub count: u64,
    pub authority: Pubkey,
    pub bump: u8,
}

#[error_code]
pub enum CounterError {
    #[msg("Unauthorized")]
    Unauthorized,

    #[msg("InsufficientFunds")]
    InsufficientFunds,
}