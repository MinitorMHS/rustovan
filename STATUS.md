# Project status

**Current release: v0.5.0.** Security support covers v0.3.0 and later releases. See [SECURITY.md](SECURITY.md) for reporting and credential-handling guidance.

| Area | Status |
| --- | --- |
| Downloads and installers | Release packages are published for Windows, Linux, macOS, and Android/Termux targets listed in the [README](README.md#supported-release-targets). Clean-machine installation and additional supported-device results are maintainer-verified; current installer signature verification is blocked because the public signing certificate is not published in the repository or release assets. |
| Wallet recovery | Verified by the maintainer with Keeper, My Wallet, and Gram Wallet for V3R1 and later, and Trust Wallet with V4R2. See [wallet compatibility](docs/validation.md). |
| Search | CPU, GPU-assisted, Hybrid, and Auto modes are available. Backend availability depends on the operating system, GPU, and driver. |
| GPU scope | GPU backends accelerate BIP39 PBKDF2. Remaining wallet derivation and address matching run on the CPU. |
| Multiple GPUs | Scheduling is implemented. A physical multi-GPU search has not yet been tested. |
| Release integrity | Signed checksum manifests are verified by the installers against the pinned OpenPGP key. |
| Dependency license inventory | Refreshed and approved by the maintainer. See the [inventory](docs/dependency-license-inventory.md). |
| Independent security audit | Not completed. The project is not externally security-certified. |

## User-facing limitations

- Wallet apps may choose a different wallet contract or account when importing a phrase. Select the same wallet version and account used during generation, then check that the restored address matches before funding it.
- Wallet apps may not support wallet contracts earlier than V3R1. Rustovan can generate those versions, but app-specific restoration is up to the user.
- Multi-GPU scheduling has no physical multi-GPU validation yet. Single-GPU and CPU use do not depend on it.
- GPU-assisted mode is not a fully GPU-resident search; PBKDF2 is the GPU-accelerated stage.
