# Supported wallet contracts

Rustovan can generate TON addresses for these wallet contracts:

| Family | Select with `--wallet` |
| --- | --- |
| Wallet V1 | `v1r1`, `v1r2`, `v1r3` |
| Wallet V2 | `v2r1`, `v2r2` |
| Wallet V3 | `v3r1`, `v3r2` |
| Wallet V4 | `v4r1`, `v4r2` |
| Wallet V5 | `v5r1` or `w5` |
| Telegram Wallet | `wallettg` |

Wallet apps may not support every contract. The maintainer-confirmed app compatibility details are in [wallet compatibility and recovery](../docs/validation.md). Versions before V3R1 may require app-specific restoration.

WalletTg has fixed mainnet, account 0, subwallet ID `0x7FFF7F11`, and an empty BIP39 passphrase. Other WalletTg account, network, and passphrase settings are rejected.

For TON's general wallet history, see the [official wallet documentation](https://docs.ton.org/contracts/standard/wallets/history).
