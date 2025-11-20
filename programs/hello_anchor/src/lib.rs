use anchor_lang::prelude::*;
use anchor_lang::solana_program::clock::Clock;
use anchor_lang::solana_program::sysvar::Sysvar;

declare_id!("AiFwWBUHtS1bZCjQmm7CHGqnpMCbF7m6idKD8FweBgdb");

#[program]
pub mod hello_anchor {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, data: u64) -> Result<()> {
        let counter = &mut ctx.accounts.new_account;
        counter.data = data;
        let old_value = 0u64;
        let new_value = counter.data;
        counter.authority = ctx.accounts.signer.key();
        msg!("Initialized by authority: {}", counter.authority);
        emit!(DataChangedEvent{
            old_value,
            new_value,
            authority: counter.authority,
            timestamp: Clock::get()?.unix_timestamp,
        });
        Ok(())
    }

    pub fn update(ctx: Context<Update>, new_data: u64) -> Result<()> {
        if ctx.accounts.signer.key() != ctx.accounts.new_account.authority {
            return err!(MyError::NotAuthorized);
        }

        let old_value = ctx.accounts.new_account.data;
        let new_value = new_data;
        ctx.accounts.new_account.data = new_value;
        msg!("Update by authority {} to {}", ctx.accounts.signer.key(), new_data);
        emit!(DataChangedEvent{
            old_value,
            new_value,
            authority: ctx.accounts.signer.key(),
            timestamp: Clock::get()?.unix_timestamp,
        });
        Ok(())
    }

    pub fn increment(ctx: Context<Update>, amount: u64) -> Result<()> {
        if ctx.accounts.signer.key() != ctx.accounts.new_account.authority {
            return err!(MyError::NotAuthorized);
        }

        require!(amount > 0, MyError::ZeroAmount);

        let old_value = ctx.accounts.new_account.data;
        let new_value = ctx.accounts.new_account.data.checked_add(amount).ok_or(MyError::Overflow)?;
        ctx.accounts.new_account.data = new_value;

        emit!(DataChangedEvent{
            old_value,
            new_value,
            authority: ctx.accounts.signer.key(),
            timestamp: Clock::get()?.unix_timestamp,
        });
        Ok(())
    }

    pub fn decrement(ctx: Context<Update>, amount: u64) -> Result<()> {
        if ctx.accounts.signer.key() != ctx.accounts.new_account.authority {
            return err!(MyError::NotAuthorized);
        }
        require!(amount > 0, MyError::ZeroAmount);

        let old_value = ctx.accounts.new_account.data;
        let new_value = ctx.accounts.new_account.data.checked_sub(amount).ok_or(MyError::Underflow)?;
        ctx.accounts.new_account.data = new_value;
        emit!(DataChangedEvent{
            old_value,
            new_value,
            authority: ctx.accounts.new_account.authority,
            timestamp: Clock::get()?.unix_timestamp,
        });
        Ok(())
    }

    pub fn close(ctx: Context<Close>) -> Result<()> {
        emit!(ClosedAccount{
            authority: ctx.accounts.new_account.authority,
            final_value: ctx.accounts.new_account.data,
            timestamp: Clock::get()?.unix_timestamp,
        });

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = signer, space = 8 + 8 + 32, seeds = [b"my-counter"], bump)]
    pub new_account: Account<'info, NewAccount>,
    #[account(mut)]
    pub signer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Update<'info> {
    #[account(mut, seeds = [b"my-counter"], bump)]
    pub new_account: Account<'info, NewAccount>,
    #[account(mut)]
    pub signer: Signer<'info>,
}

#[derive(Accounts)]
pub struct Close<'info> {
    #[account(mut, seeds = [b"my-counter"], bump, close = authority, has_one = authority)]
    pub new_account: Account<'info, NewAccount>,
    #[account(mut)]
    pub authority: Signer<'info>,
}

#[account]
pub struct NewAccount {
    pub data: u64,
    pub authority: Pubkey,
}

#[error_code]
pub enum MyError {
    #[msg("Only the authority can update this counter")]
    NotAuthorized,
    Underflow,
    Overflow,
    #[msg("Amount must be greater than zero")]
    ZeroAmount,
}

#[event]
pub struct DataChangedEvent {
    pub old_value: u64,
    pub new_value: u64,
    pub authority: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct ClosedAccount {
    pub authority: Pubkey,
    pub final_value: u64,
    pub timestamp: i64,
}