# Payout Engine Contracts

This repository contains the **Soroban (Rust)** smart contracts that power the Payout Engine's policy orchestration and on-chain execution.

## Overview

The Payout Engine uses isolated policy contracts to define how, when, and to whom funds can be disbursed. This repository provides the reference implementation for these policies.

### Core Contracts

- **Payout Policy**: Defines authorization rules (e.g., multi-sig, velocity limits) for payout execution.

## Architecture

```mermaid
graph TD
    User -->|Initiates Payout| Backend
    Backend -->|Submits TX| Soroban[Soroban Network]
    Soroban -->|Invokes| PolicyContract[Payout Policy Contract]
    PolicyContract -->|Validates| Authorization
    Authorization -->|Success| Transfer[Stellar Asset Transfer]
```

## Getting Started

### Prerequisites

- [Rust Toolchain](https://www.rust-lang.org/tools/install)
- [Soroban CLI](https://soroban.stellar.org/docs/getting-started/setup#install-the-soroban-cli)
- Target `wasm32-unknown-unknown`

### Build

```bash
make build
```

### Test

```bash
make test
```

## Deployment

1. **Build the WASM**: `make build`
2. **Install to Network**:
   ```bash
   soroban contract install --network testnet --wasm target/wasm32-unknown-unknown/release/payout_policy.wasm
   ```
3. **Deploy Instance**:
   ```bash
   soroban contract deploy --wasm-hash <WASM_HASH> --network testnet --source-account <SOURCE>
   ```

## Contributing

Please see the [Issues](https://github.com/StellarPayoutLabs/contracts/issues) for planned enhancements.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
