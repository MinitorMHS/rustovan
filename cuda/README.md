# CUDA backend

CUDA is an optional NVIDIA backend. Building it requires the NVIDIA CUDA Toolkit and `nvcc`:

```sh
cargo build --release --locked --features cuda
```

CUDA accelerates BIP39 PBKDF2. Wallet key derivation, TON address construction, and matching remain CPU stages. Runtime availability depends on the installed NVIDIA driver and hardware.
