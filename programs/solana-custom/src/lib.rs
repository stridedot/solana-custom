use anchor_lang::prelude::*;

declare_id!("6qg6FnAwoctCJM7PQXGqWHKW6rxFRVv7r4FTGdo3CyJC");

// Constants defining sizes of different components in the Message account
const DISCRIMINATOR_LEN: usize = 8;
const PUBLIC_KEY_LEN: usize = 32;
const TIMESTAMP_LEN: usize = 8;
const STRING_LEN_PREFIX: usize = 4; // stores the size of the string
const LIKES_LEN: usize = 8;
const MAX_TOPIC_LEN: usize = 50 * 4; // 50 characters max
const MAX_CONTENT_LEN: usize = 280 * 4; // 280 characters max

#[account]
pub struct Message {
    pub author: Pubkey,
    pub timestamp: i64,
    pub topic: String,
    pub content: String,
    pub likes: u64,
}

impl Message {
    pub const LEN: usize = DISCRIMINATOR_LEN
        + PUBLIC_KEY_LEN // author
        + TIMESTAMP_LEN // timestamp
        + STRING_LEN_PREFIX + MAX_TOPIC_LEN // topic
        + STRING_LEN_PREFIX + MAX_CONTENT_LEN // content
        + LIKES_LEN; // likes
}

#[derive(Accounts)]
pub struct Initialize {}

#[derive(Accounts)]
pub struct SendMessage<'info> {
    #[account(init, payer = author, space = Message::LEN)]
    pub message: Account<'info, Message>,
    #[account(mut)]
    pub author: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct LikeMessage<'info> {
    #[account(mut)]
    pub message: Account<'info, Message>,
}

#[program]
pub mod solana_custom {

    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }

    pub fn send_message(ctx: Context<SendMessage>, topic: String, content: String) -> Result<()> {
        // Accessing the message account from the context
        let message_account = &mut ctx.accounts.message;
        let author = &ctx.accounts.author;
        let clock = Clock::get()?;

        if topic.chars().count() > 50 {
            return Err(error!(ErrorCode::TopicTooLong).into());
        }

        if content.chars().count() > 280 {
            return Err(error!(ErrorCode::ContentTooLong).into());
        }
        // Setting the fields of the message account
        message_account.likes = 0;
        message_account.author = *author.key;
        message_account.timestamp = clock.unix_timestamp;
        message_account.topic = topic;
        message_account.content = content;

        Ok(())
    }

    pub fn like_message(ctx: Context<LikeMessage>) -> Result<()> {
        // Accessing the message account from the context
        let message_account = &mut ctx.accounts.message;

        // Incrementing the likes count
        message_account.likes += 1;

        Ok(())
    }
}

#[error_code]
pub enum ErrorCode {
    #[msg("The provided topic should be 50 characters long maximum.")]
    TopicTooLong,
    #[msg("The provided content should be 280 characters long maximum.")]
    ContentTooLong,
}
