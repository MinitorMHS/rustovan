# Release and maintenance plan

**Updated: 2026-11-13.** The current release is v0.3.0. Security support applies to v0.3.0 and all later published releases; earlier versions are unsupported.

## Completed for v0.3.0

- Release archives are published with a signed `SHA256SUMS.txt` manifest. Both installers verify the signature and the selected archive hash before installation.
- Clean-machine installer acceptance and additional supported-device results have been verified by the maintainer.
- The dependency license inventory is refreshed and approved by the maintainer.
- Wallet restoration is verified by the maintainer with Keeper, My Wallet, and Gram Wallet for V3R1 and later, and with Trust Wallet for V4R2. See [wallet compatibility](docs/validation.md).

## Remaining work

- Validate multi-GPU scheduling on physical multi-GPU hardware. This is optional for CPU and single-GPU use.
- Keep platform and wallet-compatibility guidance aligned with supported releases.
- Consider an independent security audit. The current security review is internal.

GPU-assisted search currently accelerates PBKDF2 only. The remaining wallet derivation and address-matching stages run on the CPU. No release date is set for additional GPU stages.

See the [current status](STATUS.md), [security policy](SECURITY.md), and [dependency license inventory](docs/dependency-license-inventory.md).
