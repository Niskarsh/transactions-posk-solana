use anchor_lang::prelude::*;

declare_id!("D2WK2bT4jvwueJLNfBJtdrddDqDbvoe9DCASpKaoWDmw");


#[program]
pub mod transactions_posk_solana {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let master = &mut ctx.accounts.master;
        master.authority = ctx.accounts.authority.key();
        master.next_index = 0;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_transaction(
        ctx: Context<AddTransaction>,
        subject_entity_id: String,
        subject_entity_type: EntityType,
        action: String,
        context_entity_id: String,
        context_entity_type: EntityType,
        tokens_involved: String,
        token_price_in_inr: String,
        created_at: String,
    ) -> Result<()> {
        // simple guards to fit our fixed account layout
        require!(subject_entity_id.len() <= 64, TrxError::StringTooLong);
        require!(action.len() <= 32, TrxError::StringTooLong);
        require!(context_entity_id.len() <= 64, TrxError::StringTooLong);
        require!(tokens_involved.len() <= 32, TrxError::StringTooLong);
        require!(token_price_in_inr.len() <= 32, TrxError::StringTooLong);
        require!(created_at.len() <= 16, TrxError::StringTooLong);

        let master = &mut ctx.accounts.master;
        let txn = &mut ctx.accounts.txn;

        txn.index = master.next_index;
        txn.creator = ctx.accounts.authority.key();
        txn.subject_entity_id = subject_entity_id;
        txn.subject_entity_type = subject_entity_type;
        txn.action = action;
        txn.context_entity_id = context_entity_id;
        txn.context_entity_type = context_entity_type;
        txn.tokens_involved = tokens_involved;
        txn.token_price_in_inr = token_price_in_inr;
        txn.created_at = created_at;

        master.next_index = master.next_index.checked_add(1).ok_or(TrxError::Overflow)?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = authority,
        space = Master::SPACE,
        seeds = [b"master", authority.key().as_ref()],
        bump
    )]
    pub master: Account<'info, Master>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AddTransaction<'info> {
    #[account(mut, has_one = authority)]
    pub master: Account<'info, Master>,

    #[account(
        init,
        payer = authority,
        space = TransactionAccount::SPACE,
        seeds = [b"txn", master.key().as_ref(), &master.next_index.to_le_bytes()],
        bump
    )]
    pub txn: Account<'info, TransactionAccount>,

    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct Master {
    pub authority: Pubkey,
    pub next_index: u64,
}
impl Master {
    // 8 (disc) + 32 pubkey + 8 u64
    pub const SPACE: usize = 8 + 32 + 8;
}

#[account]
pub struct TransactionAccount {
    pub index: u64,
    pub creator: Pubkey,
    pub subject_entity_id: String,   // <=64
    pub subject_entity_type: EntityType,
    pub action: String,              // <=32
    pub context_entity_id: String,   // <=64
    pub context_entity_type: EntityType,
    pub tokens_involved: String,     // <=32
    pub token_price_in_inr: String,  // <=32
    pub created_at: String,          // <=16
}
impl TransactionAccount {
    // account size math (Anchor Strings = 4-byte length prefix + bytes)
    pub const SPACE: usize =
        8 +        // discriminator
        8 +        // index
        32 +       // creator
        (4 + 64) + // subject_entity_id
        1 +        // subject_entity_type (u8)
        (4 + 32) + // action
        (4 + 64) + // context_entity_id
        1 +        // context_entity_type (u8)
        (4 + 32) + // tokens_involved
        (4 + 32) + // token_price_in_inr
        (4 + 16);  // created_at
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum EntityType {
    SkillValidator,
    Company,
    Candidate,
    Recruiter,
    Agency,
    SmartContract,
    Null,
}

#[error_code]
pub enum TrxError {
    #[msg("String too long for allocated account space")]
    StringTooLong,
    #[msg("Overflow")]
    Overflow,
}