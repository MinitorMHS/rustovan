# GPU kernels

`pbkdf2.wgsl` implements the BIP39 PBKDF2-HMAC-SHA512 stage used by wgpu backends. OpenCL and CUDA use backend-specific implementations. GPU backends accelerate PBKDF2 only; the remaining wallet derivation and address search stages run on the CPU.

Other wallet derivation and address-matching kernels are not implemented.
