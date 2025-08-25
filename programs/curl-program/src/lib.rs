use anchor_lang::prelude::*;

declare_id!("D8sRAjknSN9f3SAxQcM3Ht8P5gn24NvyupwTEcwHW9Zt");

#[program]
pub mod curl_program {
    use super::*;

    pub fn create_journal_entry(ctx: Context<CreateEntry>, title: String, message: String) -> Result<()> {
        let journal_entry = &mut ctx.accounts.journal_entry;
        journal_entry.owner = *ctx.accounts.owner.key;
        journal_entry.title = title;
        journal_entry.message = message;
        Ok(())
    }

    pub fn update_journal_entry(ctx: Context<UpdateEntry>, _title: String, message: String) -> Result<()> {
        let journal_entry = &mut ctx.accounts.journal_entry;
        journal_entry.message = message;
        Ok(())
    }

    pub fn delete_journal_entry(_ctx: Context<DeleteEntry>, _title: String) -> Result<()> {
        Ok(())
    }
}


#[derive(Accounts)]
#[instruction(title: String)]
pub struct CreateEntry<'info>{

    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = 8 + JournalEntryState::INIT_SPACE,
        seeds = [title.as_bytes(), owner.key().as_ref()],
        bump
    )]
    pub journal_entry: Account<'info, JournalEntryState>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(_title: String)]
pub struct UpdateEntry<'info>{

    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        realloc = 8 + JournalEntryState::INIT_SPACE,
        realloc::payer = owner,
        realloc::zero = true,
        seeds = [_title.as_bytes(), owner.key().as_ref()],
        bump
    )]
    pub journal_entry: Account<'info, JournalEntryState>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(_title: String)]
pub struct DeleteEntry<'info>{

    #[account(mut)]
    pub owner:Signer<'info>,
    #[account(
        mut,
        close = owner,
        seeds = [_title.as_bytes(), owner.key().as_ref()],
        bump
    )]
    pub journal_entry:Account<'info, JournalEntryState>,

    pub system_program:Program<'info, System>
}


#[account]
#[derive(InitSpace)]
pub struct JournalEntryState {
    pub owner: Pubkey,
    #[max_len(50)]
    pub title: String,
    #[max_len(1000)]
    pub message: String
}
