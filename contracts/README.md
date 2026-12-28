# Revenue Splitter Contracts

The repository includes two revenue-split implementations:

- EVM: `evm/RevenueSplitter.sol`
- Solana: `solana/programs/revenue-splitter/src/lib.rs`

Each contract sends 100% of recorded revenue to its network-specific wallet below.

## EVM

The EVM recipient is fixed at deployment to:

```text
0x3f22bc806632c38936c2f2b58c38094d946d8a05
```

Deploy `RevenueSplitter` with no constructor arguments. Deposit native currency by calling `depositNative()` or sending ETH directly.
Deposit ERC-20 USDC by approving the contract and calling `depositERC20(usdcAddress, amount)`.
The configured wallet calls `claim(nativeAsset)` or `claim(usdcAddress)` to withdraw its cumulative share.

Validate locally:

```bash
pnpm contracts:evm
```

Before mainnet deployment, add a tested deployment script and an audited reentrancy/upgrade
strategy. This implementation is not upgradeable and has no recipient-update function after deployment.

## Solana

The Anchor program uses a config PDA, a native SOL vault PDA, and an associated USDC token vault.
Initialize the config with recipient pubkeys and 10,000 total basis points. Use the official USDC
mint for the network:

- Ethereum USDC is an ERC-20 contract on EVM networks.
- Solana mainnet USDC mint: `EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v`

Recipients sign `claim_native` or `claim_usdc` and receive their cumulative share.

Validate locally:

```bash
cargo check --manifest-path contracts/solana/Cargo.toml
```

The Solana recipient is fixed to:

```text
EhRmtLfShz3gvNMgEmtUMMnTG1mfJMzvpFQyZWJCCZYj
```

The Solana program ID is currently a placeholder and must be generated and replaced before deployment.
