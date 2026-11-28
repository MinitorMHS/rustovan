# CPU performance checks

Use the release-mode CPU pipeline benchmark to compare BIP39 seed derivation,
wallet/address derivation, and the combined deterministic path:

```sh
cargo bench --locked --no-default-features --features cpu --bench cpu_pipeline -- --phase all --wallet v4r2 --threads 4 --seconds 5
```

The benchmark uses a fixed corpus of public, deterministic English mnemonics.
It prints aggregate counts and rates only; it does not print or save phrases,
private keys, or addresses. `full` includes BIP39 derivation through address
encoding, but excludes entropy generation and the search matcher. `wallet`
starts from precomputed seeds. `pbkdf2` measures the BIP39 seed stage, including
mnemonic serialization. `core` measures PBKDF2-HMAC-SHA512 over an already
serialized public phrase. Use `--wallet all` to run wallet/address and full
pipeline phases for every supported TON wallet contract.

PBKDF2 must keep the BIP39 parameters unchanged: HMAC-SHA512, 2048 rounds, and
a 64-byte seed. Alternative implementations require parity checks for ASCII
and Unicode passphrases, cross-target builds, and review of intermediate-state
zeroization before they can replace the current provider. Benchmark speed alone
is not enough to select a cryptographic backend.

To compare worker counts, run the same wallet and duration with several
`--threads` values. Repeat each configuration at least three times, alternate
the order, and compare medians. Keep the build profile, power mode, and machine
conditions the same. Short runs are useful for identifying obvious changes;
use longer runs before treating small differences as real.

For end-to-end search comparisons, use an impossible 48-character suffix and
the same `--max-candidates` value for each run. Do not pass `--show-secrets` or
`--output`; the benchmark should never export candidate wallet material.
