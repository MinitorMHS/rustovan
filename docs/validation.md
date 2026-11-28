# Wallet compatibility and recovery

Restoration has been verified by the maintainer with these apps:

- [Keeper](https://keeperwallet.com/) (formerly Tonkeeper), [My Wallet](https://mywallet.io/) (formerly MyTonWallet), and [Gram Wallet](https://gramwallet.io/) with wallet versions V3R1 and later
- [Trust Wallet](https://trustwallet.com/) with V4R2

Wallet contracts older than V3R1 can be generated, but compatible app support and recovery steps are app-specific.

## Restore the same wallet

When importing a phrase, select the same wallet contract and account used by Rustovan. Enter the same BIP39 passphrase if one was set. The mnemonic alone may not identify a unique TON wallet address: the wallet contract and wallet ID/account also determine the address. Some apps select or default to a newer wallet version, so compare the address shown by the app with Rustovan's output before funding or using it. See the [TON wallet derivation guide](https://docs.ton.org/blockchain-basics/standard/wallets/interact) and [Keeper's wallet-version notes](https://keeperwallet.com/en/article/how-tonkeeper-brings-gasless).

## Address format

Rustovan defaults to the non-bounceable friendly-address form. On mainnet it starts with `UQ`; the bounceable form starts with `EQ`. These are two friendly representations of the same wallet account. The `--bounceable` option selects the representation; it does not change the mnemonic or private key. TON documents the bounceable and non-bounceable prefixes in its [address-format guidance](https://docs.ton.org/develop/dapps/ton-connect/react).

Many modern wallet apps display a non-bounceable `UQ` receive address by default. Use the format shown or requested by the receiving app.

When restoring, compare the underlying account address, not only the `UQ`/`EQ` prefix.
