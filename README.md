<div align="center">
<img src="assets/rustovan-hero.svg" alt="Rustovan project banner" width="100%">

[![Rust](https://img.shields.io/badge/Rust-stable-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Termux-2563eb)](#installation)
[![Status](https://img.shields.io/badge/status-under%20development-orange)](STATUS.md)
[![Latest Release](https://img.shields.io/github/v/release/MinitorMHS/rustovan)](https://github.com/MinitorMHS/rustovan/releases)
[![CI](https://img.shields.io/github/actions/workflow/status/MinitorMHS/rustovan/rust.yml?label=CI)](https://github.com/MinitorMHS/rustovan/actions/workflows/rust.yml)
[![Downloads](https://img.shields.io/github/downloads/MinitorMHS/rustovan/total)](https://github.com/MinitorMHS/rustovan/releases)
[![Contributors](https://img.shields.io/github/contributors/MinitorMHS/rustovan)](https://github.com/MinitorMHS/rustovan/graphs/contributors)
[![Last Commit](https://img.shields.io/github/last-commit/MinitorMHS/rustovan)](https://github.com/MinitorMHS/rustovan/commits/main)
[![License: GPL-3.0](https://img.shields.io/badge/License-GPL--3.0-blue.svg)](LICENSE)

<h1>Search newly generated TON wallets for a matching address</h1>
<p>CPU-first wallet derivation with optional GPU-assisted PBKDF2 acceleration.</p>
<p><strong>Tags:</strong> TON wallet generator · TON vanity address · Toncoin · Gram · Rust · BIP39 · OpenCL · Vulkan · OpenGL · Termux</p>
</div>

> [!WARNING] Rustovan is under active development and has not received an
> independent security audit. Review the [security policy](SECURITY.md) and
> [wallet recovery guidance](docs/validation.md) before using a generated
> wallet.

## Contents

-   [Requirements](#requirements)
-   [Installation](#installation)
-   [Quick start](#quick-start)
-   [Features](#features)
-   [How it works](#how-it-works)
-   [Use cases](#use-cases)
-   [Search options](#search-options)
-   [Backends and tuning](#backends-and-tuning)
-   [Background daemon](#background-daemon)
-   [Secret handling](#secret-handling)
-   [Build from source](#build-from-source)
-   [Release binaries](#release-binaries)
-   [Documentation](#documentation)
-   [License](#license)

## Requirements

-   **Windows:** PowerShell 5.1 or newer and an internet connection. GnuPG (`gpg.exe`) is optional.
-   **Linux, macOS, and Termux:** Bash, `curl`, Python 3, and `tar`. GnuPG (`gpg`) is optional.
    Package verification also requires `sha256sum` or `shasum`.
-   **Termux dependencies:** install the required utilities with
    `pkg install curl python tar coreutils` (add `gnupg` for signature verification).

The installer downloads the package matching your operating system and
architecture from the latest GitHub release.

## Installation

The installers download the appropriate package from the latest stable
GitHub release, check the package hash from `SHA256SUMS.txt`, and add `rustovan`
to your user `PATH`. When GnuPG is installed, they also verify the detached
OpenPGP signature on the manifest. Administrator privileges are not required.

### Linux, macOS, and Termux

``` bash
curl -fsSL https://raw.githubusercontent.com/MinitorMHS/rustovan/main/install.sh | bash
```

The Bash installer supports Termux on ARM64.

### Windows

Run the following in PowerShell 5.1 or newer:

``` powershell
irm https://raw.githubusercontent.com/MinitorMHS/rustovan/main/install.ps1 | iex
```

### Verify the installation

The installer adds its directory to your saved user `PATH`. On Windows it also
updates the current PowerShell session. On Linux, macOS, and Termux, run the
printed `export PATH=...` command to use Rustovan in the current shell, or open
a new terminal. Then run:

``` sh
rustovan --help
rustovan --version
```

The installer places the executable in:

-   **Linux, macOS, and Termux:** `~/.local/bin`
-   **Windows:** `%LOCALAPPDATA%\Programs\Rustovan\bin`

### Update

Use the installed command to check for or install updates:

``` sh
rustovan update --check
rustovan update
```

Update checks and downloads require internet. Installer-helper and release API
requests time out after 20–30 seconds; archive transfers time out after five
minutes. These limits prevent a disconnected or stalled network from leaving
the command waiting indefinitely while allowing slower archive downloads.
Updates continue to use the installer verification path: GnuPG
signature verification when available, otherwise a warning and checksum-only
verification.

The `rustovan` command does not check for updates when it runs.

### Uninstall

Run `rustovan uninstall` to remove a managed installation. This command fetches
the installer helper from GitHub, so it requires internet; you can also run the
installer's uninstall action directly if you already have the script locally.

Linux, macOS, and Termux:

``` bash
curl -fsSL https://raw.githubusercontent.com/MinitorMHS/rustovan/main/install.sh | bash -s -- uninstall
```

Windows PowerShell:

``` powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/MinitorMHS/rustovan/main/install.ps1))) uninstall
```

### Installation security

When GnuPG is installed, the installer checks the signing certificate against
the pinned primary fingerprint
`84DFC9C3078E159F6C9F7BB7F27FC2AAA2FB6728` before verifying the checksum
manifest and selected archive. The public certificate is published as
[`release-signing-key.asc`](release-signing-key.asc). Without GnuPG, installation
continues after checking the archive hash against the downloaded checksum
manifest, but that manifest is not authenticated. This fallback detects
accidental corruption; it does not protect against a maliciously replaced
release and checksum manifest.

The commands above execute the current installer from the repository's
`main` branch. Review [install.sh](install.sh) or
[install.ps1](install.ps1) before running them if you want to inspect
the installation process first.

The installer reports an error if the latest release does not include a
package for the detected target. See [Release
binaries](#release-binaries) for platform coverage.

## Quick start

### 1. Run a CPU smoke search

The default non-bounceable mainnet address header starts with `U`, so
this should return immediately:

``` sh
rustovan --backend cpu --wallet v4r2 --prefix U
```

### 2. Search for a vanity suffix

Replace `yyy` with the suffix you want to find:

``` sh
rustovan --backend auto --wallet v5r1 --suffix yyy
```

### 3. Export wallet credentials

By default, Rustovan prints the address but withholds the mnemonic and
private key. To save wallet credentials, specify a new output file:

``` sh
rustovan --backend auto --wallet v5r1 --suffix yyy --output ./wallet-secrets.txt
```

> [!CAUTION] `--output` writes **plaintext wallet credentials**. Use a
> trusted machine and protect the file. Existing files are never
> overwritten.
>
> Without `--output` or `--show-secrets`, generated wallet credentials
> are not recoverable. `--show-secrets` prints credentials to stdout,
> where terminal recording or shell logs may capture them.

The text export begins with `format=rustovan-wallet-export-v1` and records
the wallet version, network, bounceability, account, derivation path, and
whether a BIP39 passphrase was set. It never stores the passphrase itself;
when `bip39_passphrase_set=true`, you must keep the exact passphrase with
your recovery backup. The export also records the format of the 32-byte
Ed25519 private-key seed in hexadecimal.

## Features

- Wallet contracts V1R1–V5R1/W5 and WalletTg
- 12-word BIP39 mnemonics and TON SLIP-0010 Ed25519 derivation
- Mainnet/testnet and bounceable/non-bounceable friendly addresses
- Repeatable prefix, suffix, and exact-address criteria with `all` and `any` match modes
- CPU, GPU-assisted, Hybrid, and Auto search backends
- Optional background daemon, multi-device search, and age-encrypted output builds

## How it works

<div align="center">
<img src="assets/search-pipeline.svg" alt="Rustovan search pipeline. GPU acceleration is limited to PBKDF2; wallet derivation and address matching run on the CPU." width="100%">
</div>

GPU backends accelerate PBKDF2 only. Candidate generation, key derivation,
public-key generation, wallet construction, address encoding, and matching
run on the CPU. GPU-assisted matches are re-derived on the CPU before return.

## Use cases

### CPU-only search

Use the CPU backend when you do not want to use GPU drivers or
GPU-assisted PBKDF2:

``` sh
rustovan --backend cpu --wallet v5r1 --suffix yyy --output ./wallet-secrets.txt
```

### Automatic backend selection

`auto` measures the available CPU and GPU-assisted routes, then selects
the fastest route measured for the current run:

``` sh
rustovan --backend auto --wallet v5r1 --prefix yyy --output ./wallet-secrets.txt
```

### Search multiple patterns

Repeat `--prefix`, `--suffix`, or `--exact` to provide multiple
criteria.

With `any`, the search stops when the first criterion matches:

``` sh
rustovan --wallet v5r1 --prefix alpha --suffix omega --match-mode any --output ./wallet-secrets.txt
```

With `all`, Rustovan searches for a separate wallet for each criterion:

``` sh
rustovan --wallet v5r1 --prefix alpha --suffix omega --match-mode all --output ./wallet-secrets.txt
```

Use `--max-candidates` when searching exact addresses. Exact search is a
random search; it cannot target a wallet directly.

### Inspect devices and performance

``` sh
rustovan devices
rustovan threads
rustovan benchmark
```

## Search options

  -----------------------------------------------------------------------
  Option                              Description
  ----------------------------------- -----------------------------------
  `--wallet`                          Select `v1r1`, `v1r2`, `v1r3`,
                                      `v2r1`, `v2r2`, `v3r1`, `v3r2`,
                                      `v4r1`, `v4r2`, `v5r1`/`w5`, or
                                      `wallettg`. Default: `v5r1`.

  `--prefix`, `--suffix`, `--exact`   Set an address criterion. Exact
                                      addresses must be 48-character
                                      friendly addresses. Repeat a flag
                                      to add criteria.

  `--match-mode all` /                `all` (default) searches for a
  `--match-mode any`                  distinct wallet per criterion;
                                      `any` stops after the first
                                      criterion matches.

  `--case-sensitive`                  Make prefix and suffix comparisons
                                      case-sensitive. Exact addresses are
                                      always byte-exact.

  `--bounceable`, `--testnet`         Select friendly-address flags and
                                      network.

  `--account N`                       Select the hardened path
                                      `m/44'/607'/N'`. For W5, `N` is
                                      also its subwallet number.

  `--prompt-passphrase`               Prompt for a hidden BIP39
                                      passphrase. It changes the derived
                                      wallet; it does not encrypt the
                                      mnemonic.

  `--max-candidates N`                Stop after `N` generated
                                      candidates. Required for `--exact`.

  `--output PATH`, `--show-secrets`   Choose a secret export method.
                                      `--output` creates a file;
                                      `--show-secrets` prints credentials
                                      to stdout.
  -----------------------------------------------------------------------

Prefix text is matched after the friendly-address header. For example,
on default mainnet non-bounceable addresses, `--prefix yyy` searches for
`UQyyy`; with `--bounceable`, it searches for `EQyyy`. Testnet headers
are `0Q` (non-bounceable) and `kQ` (bounceable).

Prefix and suffix matching is case-insensitive by default. To search for
a suffix beginning with a hyphen, use `--suffix=-xxx`.

If a prefix already contains a recognized header (`UQ`, `EQ`, `0Q`, or
`kQ`), it must match the selected network and bounceability mode. Rustovan
rejects conflicting headers instead of beginning a search that cannot
match. Exact addresses are also checked against the selected header and
generated workchain before search. Exact searches require
`--max-candidates` because random wallet generation cannot feasibly target
an arbitrary address directly.

### WalletTg limitations

WalletTg uses a fixed mainnet derivation with account 0 and an empty
BIP39 passphrase. Nonzero `--account`, a non-empty passphrase, and
`--testnet` are not supported for WalletTg.

Importing an existing mnemonic and WalletTg key rotation are not
implemented. If you use a BIP39 passphrase with another wallet version,
keep it with your recovery backup: restoring requires the same mnemonic
and passphrase.

For the complete command reference:

``` sh
rustovan --help
```

## Backends and tuning

  -----------------------------------------------------------------------
  Backend                             Behavior
  ----------------------------------- -----------------------------------
  `cpu`                               Runs candidate generation and
                                      wallet derivation on the CPU.

  `auto`                              Default. For short finite searches
                                      it uses a CPU fast path. Otherwise,
                                      it measures CPU-only, GPU-only, and
                                      concurrent CPU+GPU routes, then
                                      selects the fastest measured route.

  `hybrid`                            Benchmarks available GPU routes and
                                      CPU worker configurations, then
                                      searches with CPU and GPU lanes
                                      running concurrently.

  `opengl`, `opencl`, `vulkan`,       Request a specific GPU backend.
  `dx12`, `dx11`, `metal`, `cuda`     Availability depends on the target
                                      OS, build features, GPU, and
                                      driver. CUDA requires an opt-in
                                      build.
  -----------------------------------------------------------------------

Calibration uses deterministic public test candidates, not random wallet
candidates, and does not save wallet credentials. Measurements are
estimates: device load and thermal state can change which route is
fastest.

See [wallet compatibility and recovery](docs/validation.md) before
importing a generated phrase into another wallet app.

### Useful diagnostic commands

``` sh
rustovan devices
rustovan capabilities
rustovan threads
rustovan benchmark
rustovan gpu-self-test --backend opengl
```

### Performance controls

-   `--threads 0` uses the available logical CPU threads.
-   `--gpu-batch 0` lets the program derive a device limit and tune its
    dispatch size. A positive value caps the tuning and dispatch size.
-   `--gpu-devices N` requests multiple compatible devices. Additional
    devices must pass PBKDF2 parity checks before receiving work.

Multi-device search is not implemented for Direct3D 11 or CUDA.

Multi-GPU scheduling is implemented, but a physical multi-GPU search has
not yet been tested.

Hybrid mode benchmarks CPU-search and GPU-result worker splits within the
configured `--threads` budget. With a one-thread budget, it assigns one worker
to each lane so both can run. This avoids the previous CPU oversubscription
on multi-thread systems, which could make other applications feel unresponsive.

## Background daemon

The daemon supports one background search at a time. Search options
follow `daemon start`:

``` sh
rustovan daemon start --wallet v4r2 --backend auto --suffix yyy --output ./wallet.txt
rustovan daemon status
rustovan daemon stop
```

These commands work on Windows, Linux, macOS, and Termux.

Without `--output`, the daemon warns that a found mnemonic and private
key will be withheld and cannot be recovered from its log. Daemon mode
rejects `--show-secrets`.

## Secret handling

### Age-encrypted output

The optional `sealed-output` build embeds an age public recipient at
compile time. It rejects `--show-secrets` and writes encrypted results.

A default sealed build is CPU-only, so mnemonic and passphrase inputs
stay off GPU devices and drivers. The public recipient is embedded in
the executable and is not secret. Keep the matching private identity
secure.

PowerShell example using a classic age X25519 identity:

``` powershell
age-keygen -o .\my-age-identity.txt
$env:TON_VANITY_AGE_RECIPIENT = (age-keygen -y .\my-age-identity.txt).Trim()
cargo build --release --locked --no-default-features --features cpu,sealed-output --target-dir .\target-sealed
Remove-Item Env:TON_VANITY_AGE_RECIPIENT
```

Run the sealed binary with `--output .\result.age`, then decrypt with
the matching identity:

``` powershell
age -d -i .\my-age-identity.txt .\result.age > .\wallet-secrets.txt
```

The embedded Rust age library accepts classic X25519 recipients and
tagged post-quantum hardware recipients (`age1tagpq1...`). Standard
software `age1pq1...` recipients are rejected.

`sealed-output-gpu` opts into GPU use and warns that GPU devices and
drivers receive mnemonic/passphrase-derived inputs.

Sealed output protects the result file at rest; it cannot make an
untrusted host safe or prevent inspection of process memory. See
[SECURITY.md](SECURITY.md).

## Build from source

### Build requirements

-   **All platforms:** stable Rust and Cargo.

-   **Windows:** the MSVC Rust toolchain and Visual Studio C++ Build
    Tools.

-   **Linux:** C build tools, `pkg-config`, and OpenSSL development
    headers. On Debian or Ubuntu:

    ``` sh
    sudo apt-get update
    sudo apt-get install -y build-essential pkg-config libssl-dev
    ```

-   **macOS:** Xcode Command Line Tools, Homebrew, `openssl@3`, and
    `pkg-config`.

-   **GPU acceleration:** a compatible GPU and runtime driver. CPU mode
    does not require a GPU.

### Default build

``` sh
cargo build --release --locked
```

### macOS: configure Homebrew OpenSSL

``` sh
brew install openssl@3 pkg-config
export OPENSSL_DIR="$(brew --prefix openssl@3)"
export PKG_CONFIG_PATH="$OPENSSL_DIR/lib/pkgconfig"
cargo build --release --locked
```

### CPU-only build

Use this configuration to omit GPU backends:

``` sh
cargo build --release --locked --no-default-features --features cpu
```

### Termux / Android

Termux can build the default GPU-enabled configuration. Whether a
backend runs depends on the phone's GPU driver and runtime.

The release binary targets Android API 30 (Android 11) and newer.

Install native dependencies first:

``` sh
pkg install rust clang openssl pkg-config
```

### CUDA (opt-in)

The default feature set enables CPU search, OpenGL/GLES, Vulkan, OpenCL,
and Windows Direct3D 11, as well as wgpu's platform-specific Direct3D 12
and Metal backends.

CUDA is opt-in and requires the CUDA Toolkit and `nvcc`:

``` sh
cargo build --release --locked --features cuda
```

## Release binaries

Download the package for your operating system and architecture from
[GitHub Releases](https://github.com/MinitorMHS/rustovan/releases). The
v0.5.0 release includes `SHA256SUMS.txt` and the detached signature
`SHA256SUMS.txt.asc`. The public signing certificate is not currently
published in the repository or release assets, so users cannot verify that
signature from the published files alone.

### Supported release targets

The release workflow builds:

-   **Windows:** x86_64 and ARM64 (`rustovan.exe`)
-   **Linux glibc:** amd64, ARM64, hard-float ARMv7, and RV64GC
-   **Linux musl:** amd64 and ARM64
-   **macOS:** Intel and Apple Silicon
-   **Android / Termux:** ARM64

The musl packages are separate from the glibc Linux packages. Linux
cross-target builds use the `cross-openssl` feature to build OpenSSL for
their target. Android uses `android-cross` and targets Android API 30 or
newer. Other targets use Cargo's default backend features.

Backend availability depends on the target OS, GPU, and runtime
libraries.

## Documentation

-   [Wallet compatibility and recovery](docs/validation.md)
-   [Supported wallet contracts](contracts/registry.md)
-   [Dependency license inventory](docs/dependency-license-inventory.md)
-   [Security policy](SECURITY.md)
-   [Project status and limitations](STATUS.md)

## License

Rustovan is licensed under the GNU General Public License v3.0. You may use, modify, and redistribute it under the terms of the license. If you distribute Rustovan or modified versions, you must comply with the GPL-3.0 requirements. See [LICENSE](LICENSE) for the full license text.

------------------------------------------------------------------------

<div align="center">
**Rustovan** · Search locally. Validate carefully. Protect your secrets.
</div>
