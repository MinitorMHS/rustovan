# GPU support

GPU backends accelerate BIP39 PBKDF2. Candidate generation, SLIP-0010 key derivation, Ed25519 public-key derivation, TON wallet/address construction, and matching run on the CPU.

Multi-device scheduling is implemented. Physical multi-GPU search has not yet been tested. This does not affect CPU or single-GPU use.

Additional GPU stages are future work; no delivery schedule is set.
