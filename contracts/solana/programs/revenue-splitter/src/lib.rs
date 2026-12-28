use anchor_lang::prelude::*;
use anchor_lang::solana_program::system_instruction;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

declare_id!("11111111111111111111111111111111");

pub const MAX_RECIPIENTS: usize = 8;
pub const TOTAL_BPS: u64 = 10_000;
pub const REVENUE_RECIPIENT: Pubkey = pubkey!("EhRmtLfShz3gvNMgEmtUMMnTG1mfJMzvpFQyZWJCCZYj");

#[program]
pub mod revenue_splitter {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.authority = ctx.accounts.authority.key();
        config.recipients = vec![Recipient {
            account: REVENUE_RECIPIENT,
            basis_points: TOTAL_BPS as u16,
            native_claimed: 0,
            usdc_claimed: 0,
        }];
        config.native_vault_bump = ctx.bumps.native_vault;
        config.bump = ctx.bumps.config;
        config.native_received = 0;
        config.usdc_received = 0;
        Ok(())
    }

    pub fn initialize_usdc_vault(ctx: Context<InitializeUsdcVault>) -> Result<()> {
        require!(
            ctx.accounts.authority.key() == ctx.accounts.config.authority,
            ErrorCode::Unauthorized
        );
        Ok(())
    }

    pub fn deposit_native(ctx: Context<DepositNative>, amount: u64) -> Result<()> {
        require!(amount > 0, ErrorCode::InvalidAmount);

        let ix = system_instruction::transfer(
            ctx.accounts.payer.key,
            ctx.accounts.native_vault.key,
            amount,
        );
        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.payer.to_account_info(),
                ctx.accounts.native_vault.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
        )?;

        let config = &mut ctx.accounts.config;
        config.native_received = config.native_received.checked_add(amount).ok_or(ErrorCode::Overflow)?;
        Ok(())
    }

    pub fn deposit_usdc(ctx: Context<DepositUsdc>, amount: u64) -> Result<()> {
        require!(amount > 0, ErrorCode::InvalidAmount);
        let cpi_accounts = Transfer {
            from: ctx.accounts.payer_token.to_account_info(),
            to: ctx.accounts.usdc_vault.to_account_info(),
            authority: ctx.accounts.payer.to_account_info(),
        };
        token::transfer(
            CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts),
            amount,
        )?;

        let config = &mut ctx.accounts.config;
        config.usdc_received = config.usdc_received.checked_add(amount).ok_or(ErrorCode::Overflow)?;
        Ok(())
    }

    pub fn claim_native(ctx: Context<ClaimNative>) -> Result<()> {
        let recipient_index = find_recipient(&ctx.accounts.config.recipients, ctx.accounts.recipient.key())?;
        let config = &ctx.accounts.config;
        let recipient = &config.recipients[recipient_index];

        let entitled = ((config.native_received as u128)
            .checked_mul(recipient.basis_points as u128)
            .ok_or(ErrorCode::Overflow)?
            .checked_div(TOTAL_BPS as u128)
            .ok_or(ErrorCode::Overflow)?)
            .try_into()
            .map_err(|_| error!(ErrorCode::Overflow))?;
        require!(entitled > recipient.native_claimed, ErrorCode::NothingToClaim);
        let amount = entitled - recipient.native_claimed;

        let config_key = config.key();
        let seeds: &[&[u8]] = &[
            b"revenue-native-vault",
            config_key.as_ref(),
            &[config.native_vault_bump],
        ];
        let signer = &[seeds];
        let ix = system_instruction::transfer(
            ctx.accounts.native_vault.key,
            ctx.accounts.recipient.key,
            amount,
        );
        anchor_lang::solana_program::program::invoke_signed(
            &ix,
            &[
                ctx.accounts.native_vault.to_account_info(),
                ctx.accounts.recipient.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
            signer,
        )?;

        let config = &mut ctx.accounts.config;
        config.recipients[recipient_index].native_claimed = entitled;
        Ok(())
    }

    pub fn claim_usdc(ctx: Context<ClaimUsdc>) -> Result<()> {
        let recipient_index = find_recipient(&ctx.accounts.config.recipients, ctx.accounts.recipient.key())?;
        let config = &ctx.accounts.config;
        let recipient = &config.recipients[recipient_index];

        let entitled = ((config.usdc_received as u128)
            .checked_mul(recipient.basis_points as u128)
            .ok_or(ErrorCode::Overflow)?
            .checked_div(TOTAL_BPS as u128)
            .ok_or(ErrorCode::Overflow)?)
            .try_into()
            .map_err(|_| error!(ErrorCode::Overflow))?;
        require!(entitled > recipient.usdc_claimed, ErrorCode::NothingToClaim);
        let amount = entitled - recipient.usdc_claimed;

        let seeds: &[&[u8]] = &[
            b"revenue-config",
            config.authority.as_ref(),
            &[config.bump],
        ];
        let signer = &[seeds];
        let cpi_accounts = Transfer {
            from: ctx.accounts.usdc_vault.to_account_info(),
            to: ctx.accounts.recipient_token.to_account_info(),
            authority: ctx.accounts.config.to_account_info(),
        };
        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                cpi_accounts,
                signer,
            ),
            amount,
        )?;

        let config = &mut ctx.accounts.config;
        config.recipients[recipient_index].usdc_claimed = entitled;
        Ok(())
    }
}

fn find_recipient(recipients: &[Recipient], account: Pubkey) -> Result<usize> {
    recipients
        .iter()
        .position(|recipient| recipient.account == account)
        .ok_or_else(|| error!(ErrorCode::Unauthorized))
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct Recipient {
    pub account: Pubkey,
    pub basis_points: u16,
    pub native_claimed: u64,
    pub usdc_claimed: u64,
}

#[account]
pub struct RevenueConfig {
    pub authority: Pubkey,
    pub recipients: Vec<Recipient>,
    pub native_vault_bump: u8,
    pub bump: u8,
    pub native_received: u64,
    pub usdc_received: u64,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Recipients must be unique and total exactly 10000 basis points")]
    InvalidRecipients,
    #[msg("Amount must be greater than zero")]
    InvalidAmount,
    #[msg("Numeric overflow")]
    Overflow,
    #[msg("Nothing is available to claim")]
    NothingToClaim,
    #[msg("The signer is not a configured recipient")]
    Unauthorized,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = authority,
        space = 462,
        seeds = [b"revenue-config", authority.key().as_ref()],
        bump
    )]
    pub config: Account<'info, RevenueConfig>,
    #[account(mut)]
    pub authority: Signer<'info>,
    /// CHECK: PDA used as the native SOL vault
    #[account(
        seeds = [b"revenue-native-vault", config.key().as_ref()],
        bump
    )]
    pub native_vault: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct InitializeUsdcVault<'info> {
    pub config: Account<'info, RevenueConfig>,
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        seeds = [b"revenue-usdc-vault", config.key().as_ref()],
        bump,
        token::mint = mint,
        token::authority = config
    )]
    pub usdc_vault: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct DepositNative<'info> {
    #[account(mut)]
    pub config: Account<'info, RevenueConfig>,
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: PDA used only as a lamport vault
    #[account(
        mut,
        seeds = [b"revenue-native-vault", config.key().as_ref()],
        bump = config.native_vault_bump
    )]
    pub native_vault: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct DepositUsdc<'info> {
    #[account(mut)]
    pub config: Account<'info, RevenueConfig>,
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = payer
    )]
    pub payer_token: Account<'info, TokenAccount>,
    #[account(
        mut,
        seeds = [b"revenue-usdc-vault", config.key().as_ref()],
        bump,
        token::authority = config,
        token::mint = mint
    )]
    pub usdc_vault: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct ClaimNative<'info> {
    #[account(mut)]
    pub config: Account<'info, RevenueConfig>,
    #[account(mut)]
    pub recipient: Signer<'info>,
    /// CHECK: PDA used only as a lamport vault
    #[account(
        mut,
        seeds = [b"revenue-native-vault", config.key().as_ref()],
        bump = config.native_vault_bump
    )]
    pub native_vault: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ClaimUsdc<'info> {
    #[account(mut)]
    pub config: Account<'info, RevenueConfig>,
    #[account(mut)]
    pub recipient: Signer<'info>,
    #[account(
        mut,
        seeds = [b"revenue-usdc-vault", config.key().as_ref()],
        bump,
        token::authority = config,
        token::mint = mint
    )]
    pub usdc_vault: Account<'info, TokenAccount>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = recipient
    )]
    pub recipient_token: Account<'info, TokenAccount>,
    pub mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
}
