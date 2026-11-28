# Build from source

Build instructions for users are in the [README](README.md#build-from-source). The default command is `cargo build --release --locked`.

CUDA is an opt-in backend and requires the NVIDIA CUDA Toolkit and `nvcc`; see [cuda/README.md](cuda/README.md). GPU support at runtime depends on the target operating system and installed drivers.
