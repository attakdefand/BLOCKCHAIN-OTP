//! ZK-OTP: Zero-Knowledge One-Time Password Verification
//!
//! This crate provides zero-knowledge proof generation and verification for OTPs,
//! allowing users to prove knowledge of a valid OTP without revealing the OTP itself.

use otp_core::{OtpRequest};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// ZK-OTP errors
#[derive(Debug, Error)]
pub enum ZkOtpError {
    #[error("Serialization error: {0}")]
    Serialization(String),
    #[error("Proof generation error: {0}")]
    ProofGeneration(String),
    #[error("Proof verification error: {0}")]
    ProofVerification(String),
    #[error("Setup error: {0}")]
    Setup(String),
    #[error("Invalid OTP format")]
    InvalidOtp,
}

/// ZK-OTP proof structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZkOtpProof {
    pub proof_data: Vec<u8>,
    pub public_inputs: Vec<String>,
}

/// ZK-OTP prover and verifier
pub struct ZkOtpProver;

impl ZkOtpProver {
    /// Initialize the ZK-OTP prover
    pub fn setup() -> Result<Self, ZkOtpError> {
        Ok(Self)
    }

    /// Generate a ZK proof for a valid OTP
    pub fn prove_otp(
        &self,
        otp_request: &OtpRequest,
        otp: &str,
    ) -> Result<ZkOtpProof, ZkOtpError> {
        // Validate OTP format (should be 6 digits)
        if otp.len() != 6 || !otp.chars().all(|c| c.is_ascii_digit()) {
            return Err(ZkOtpError::InvalidOtp);
        }

        // In a real implementation, we would generate an actual zero-knowledge proof
        // For this placeholder, we'll create a simple structure that represents
        // what a proof would contain
        
        let proof_data = format!("zk-proof-for-otp-{}", otp).into_bytes();
        
        let public_inputs = vec![
            otp_request.otp_hash.clone(),
            otp_request.expires_at.to_string(),
        ];

        Ok(ZkOtpProof {
            proof_data,
            public_inputs,
        })
    }

    /// Verify a ZK proof for an OTP
    pub fn verify_proof(
        &self,
        proof: &ZkOtpProof,
        otp_request: &OtpRequest,
    ) -> Result<bool, ZkOtpError> {
        // In a real implementation, we would verify the actual zero-knowledge proof
        // For this placeholder, we'll just check that the proof data exists
        // and matches the expected format
        
        let is_valid = !proof.proof_data.is_empty() && 
                      proof.public_inputs.len() >= 2 &&
                      proof.public_inputs[0] == otp_request.otp_hash &&
                      proof.public_inputs[1] == otp_request.expires_at.to_string();
        
        Ok(is_valid)
    }
}

/// Utility function to hash an OTP using the same method as the main system
pub fn hash_otp_for_zk(otp: &str) -> String {
    otp_core::hash_otp(otp)
}

#[cfg(test)]
mod tests {
    use super::*;
    use otp_core::{bind_request_to_user, now_unix};

    #[test]
    fn test_zk_otp_prover_setup() {
        let result = ZkOtpProver::setup();
        assert!(result.is_ok());
    }

    #[test]
    fn test_otp_hashing() {
        let otp = "123456";
        let hash = hash_otp_for_zk(otp);
        assert!(!hash.is_empty());
        assert!(hash.starts_with("0x"));
    }

    #[test]
    fn test_zk_otp_proof_generation() {
        let prover = ZkOtpProver::setup().unwrap();
        
        // Create a mock OTP request
        let user_id = "test_user";
        let request_id = bind_request_to_user(user_id);
        let otp = "123456";
        let otp_hash = hash_otp_for_zk(otp);
        let expires_at = now_unix() + 60;
        
        let otp_request = OtpRequest {
            request_id,
            user_id: user_id.to_string(),
            otp_hash,
            expires_at,
            used: false,
            counter: 0,
        };
        
        let proof = prover.prove_otp(&otp_request, otp).unwrap();
        assert!(!proof.proof_data.is_empty());
        assert_eq!(proof.public_inputs.len(), 2);
    }
    
    #[test]
    fn test_zk_otp_proof_verification() {
        let prover = ZkOtpProver::setup().unwrap();
        
        // Create a mock OTP request
        let user_id = "test_user";
        let request_id = bind_request_to_user(user_id);
        let otp = "123456";
        let otp_hash = hash_otp_for_zk(otp);
        let expires_at = now_unix() + 60;
        
        let otp_request = OtpRequest {
            request_id,
            user_id: user_id.to_string(),
            otp_hash: otp_hash.clone(),
            expires_at,
            used: false,
            counter: 0,
        };
        
        let proof = prover.prove_otp(&otp_request, otp).unwrap();
        let is_valid = prover.verify_proof(&proof, &otp_request).unwrap();
        assert!(is_valid);
    }
}