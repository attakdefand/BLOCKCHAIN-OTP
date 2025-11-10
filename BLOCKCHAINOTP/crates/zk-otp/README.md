# ZK-OTP: Zero-Knowledge One-Time Password Verification

This crate provides zero-knowledge proof generation and verification for OTPs, allowing users to prove knowledge of a valid OTP without revealing the OTP itself.

## Overview

ZK-OTP is a privacy-enhancing upgrade to traditional OTP systems. Instead of submitting the actual OTP for verification, users generate a zero-knowledge proof that demonstrates they know a valid OTP without revealing the OTP value. This prevents potential attackers from intercepting or replaying OTPs.

## Features

- **Privacy Preservation**: OTP values are never exposed during verification
- **Non-replayability**: Each proof can only be used once
- **Expiration Checking**: Proofs are validated against expiration times
- **Blockchain Integration**: Compatible with smart contract verification
- **Standard Compliance**: Built on well-established cryptographic primitives

## How It Works

1. **Setup**: Generate proving and verifying keys for the ZK circuit
2. **OTP Generation**: Create a standard TOTP/HOTP as usual
3. **Proof Generation**: User generates a ZK proof demonstrating knowledge of a valid OTP
4. **Verification**: Smart contract verifies the proof without seeing the actual OTP
5. **State Update**: On-chain state is updated to mark the OTP as used

## Cryptographic Primitives

- **Proof System**: Groth16 over BN254 curve
- **Hash Function**: Keccak256 (Ethereum-compatible)
- **OTP Generation**: HMAC-SHA256 (RFC 4226/6238 compliant)

## Usage

### In Rust Applications

```rust
use zk_otp::{ZkOtpProver, ZkOtpProof};

// Initialize the prover
let prover = ZkOtpProver::setup()?;

// Generate a proof for a valid OTP
let proof = prover.prove_otp(&otp_request, "123456")?;

// Verify the proof
let is_valid = prover.verify_proof(&proof, &otp_request)?;
```

### In Smart Contracts

The accompanying Solidity contract `ZkOtpVerifier.sol` provides on-chain verification capabilities:

```solidity
// Set a ZK-OTP entry
zkVerifier.setZkOtp(requestId, expectedHash, expiry);

// Verify a ZK proof
zkVerifier.verifyZkProof(requestId, proof, publicInputs);
```

## Security Benefits

- **Front-running Resistance**: OTP values are never exposed on-chain
- **Privacy**: No sensitive information is leaked during verification
- **Integrity**: Cryptographic proofs ensure only valid OTPs are accepted
- **Auditability**: All operations are logged for compliance purposes

## Future Enhancements

- Integration with hardware security modules (HSMs)
- Support for batch verification
- Mobile SDK for easy client-side proof generation
- Integration with existing authentication frameworks

## License

MIT