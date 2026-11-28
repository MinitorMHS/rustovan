# Security policy

## Supported releases

Security updates apply to Rustovan **v0.3.0 and every later published release**. Releases earlier than v0.3.0 are outside this policy.

## Report a vulnerability

Use GitHub's private vulnerability reporting feature under **Security → Advisories → Report a vulnerability**. Do not report suspected vulnerabilities in public issues or discussions.

Never include a real recovery phrase, private key, passphrase, wallet backup, or unredacted secret-bearing log. Use synthetic test data and include the affected release, operating system, backend, impact, and reproduction steps.

## Protect wallet credentials

- Wallet credentials are withheld from normal search output. `--show-secrets` prints them to standard output; `--output` writes them as plaintext. Protect the terminal and the output file.
- An optional `sealed-output` build encrypts the result file for the configured age recipient. This protects the file at rest; it does not protect secrets from a compromised or untrusted computer running the program.
- GPU-assisted modes send PBKDF2 inputs to the selected GPU runtime. Use a trusted device and driver.
- Keep the recovery phrase and any BIP39 passphrase backed up. A different passphrase derives a different wallet. After restoring, compare the displayed address with Rustovan's address before sending funds.

## Release verification

Release checksums are signed with OpenPGP. Installers verify the signed checksum manifest against primary fingerprint `84DFC9C3078E159F6C9F7BB7F27FC2AAA2FB6728` before installing a package. Manual verification instructions are in the [README](README.md#installation-security); the public certificate is [release-signing-key.asc](release-signing-key.asc).

The v0.3.0 release signature was verified against this key. Signature verification confirms the manifest came from the signing key; it does not prove source-to-binary reproducibility or protect against a compromised installer, operating system, or local GnuPG installation.

## Review scope

The project has internal source review and automated dependency checks, but **has not had an independent external security audit**. The latest hosted dependency audit passed with a documented exception for `basic-toml`, used in optional age internationalization build tooling. The normal release build does not enable the optional age feature.
