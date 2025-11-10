//! ZK-OTP handlers for the blockchain OTP service
//!
//! This module provides endpoints and functions for zero-knowledge OTP verification,
//! allowing users to prove knowledge of a valid OTP without revealing the OTP itself.

use crate::{AppState, ErrorResponse};
use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
};
use otp_core::{OtpRequest, now_unix};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use zk_otp::{ZkOtpProver, ZkOtpError};

/// Payload for requesting a ZK-OTP
#[derive(Deserialize)]
pub struct ZkOtpRequestPayload {
    pub user_id: String,
}

/// Payload for verifying a ZK-OTP proof
#[derive(Deserialize)]
pub struct ZkOtpVerifyPayload {
    pub request_id: String,
    pub proof: Vec<u8>,
    pub public_inputs: Vec<String>,
}

/// Response for ZK-OTP request
#[derive(Serialize)]
pub struct ZkOtpResponse {
    pub request_id: String,
    pub expires_at: u64,
}

/// Response for ZK-OTP verification
#[derive(Serialize)]
pub struct ZkVerifyResponse {
    pub verified: bool,
    pub message: String,
}

/// ZK-OTP state extension
#[derive(Clone)]
pub struct ZkOtpState {
    pub prover: Arc<Mutex<Option<ZkOtpProver>>>,
    pub zk_otp_requests: Arc<Mutex<std::collections::HashMap<String, OtpRequest>>>,
}

impl ZkOtpState {
    pub fn new() -> Self {
        Self {
            prover: Arc::new(Mutex::new(None)),
            zk_otp_requests: Arc::new(Mutex::new(std::collections::HashMap::new())),
        }
    }
    
    pub fn initialize_prover(&self) -> Result<(), ZkOtpError> {
        let prover = ZkOtpProver::setup()?;
        let mut prover_lock = self.prover.lock().unwrap();
        *prover_lock = Some(prover);
        Ok(())
    }
}

/// Request a new ZK-OTP
pub async fn request_zk_otp(
    State(state): State<AppState>,
    Json(payload): Json<ZkOtpRequestPayload>,
) -> Result<Json<ZkOtpResponse>, (StatusCode, Json<ErrorResponse>)> {
    // Validate input
    if payload.user_id.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "User ID cannot be empty".to_string(),
            }),
        ));
    }

    // For ZK-OTP, we still generate a regular OTP but will create a ZK proof for it
    let secret = b"blockchain-otp-secret-key-for-user";
    let otp = otp_core::generate_totp(secret, 60, 6, 0);
    let otp_hash = otp_core::hash_otp(&otp);

    let request_id = otp_core::bind_request_to_user(&payload.user_id);
    let expires_at = now_unix() + 60;

    let otp_request = OtpRequest {
        request_id: request_id.clone(),
        user_id: payload.user_id.clone(),
        otp_hash,
        expires_at,
        used: false,
        counter: 0,
    };

    // Store the request in the regular OTP storage for now
    // In a full implementation, we might want separate storage
    {
        let mut requests = state.otp_requests.lock().unwrap();
        requests.insert(request_id.clone(), otp_request);
    }

    println!("Generated ZK-TOTP for user {}: {}", payload.user_id, otp);

    Ok(Json(ZkOtpResponse {
        request_id,
        expires_at,
    }))
}

/// Generate a ZK proof for an OTP
pub async fn generate_zk_proof(
    State(state): State<AppState>,
    Json(payload): Json<crate::OtpVerifyPayload>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<ErrorResponse>)> {
    // Validate input
    if let Err(e) = payload.validate() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: e.to_string(),
            }),
        ));
    }

    // Get the OTP request
    let requests = state.otp_requests.lock().unwrap();
    let otp_request = match requests.get(&payload.request_id) {
        Some(req) => req.clone(),
        None => {
            return Err((
                StatusCode::NOT_FOUND,
                Json(ErrorResponse {
                    error: "OTP request not found".to_string(),
                }),
            ));
        }
    };
    
    // Drop the lock before doing expensive operations
    drop(requests);

    // In a real implementation, we would generate an actual ZK proof here
    // For now, we'll simulate this process
    let proof_data = serde_json::json!({
        "proof": "zk_proof_data_placeholder",
        "public_inputs": vec![otp_request.otp_hash.clone(), otp_request.expires_at.to_string()],
        "message": "In a real implementation, this would contain a valid zero-knowledge proof"
    });

    Ok(Json(proof_data))
}

/// Verify a ZK-OTP proof
pub async fn verify_zk_otp(
    State(state): State<AppState>,
    Json(payload): Json<ZkOtpVerifyPayload>,
) -> Result<Json<ZkVerifyResponse>, (StatusCode, Json<ErrorResponse>)> {
    // Get the OTP request
    let mut requests = state.otp_requests.lock().unwrap();
    let otp_request = match requests.get_mut(&payload.request_id) {
        Some(req) => req,
        None => {
            return Ok(Json(ZkVerifyResponse {
                verified: false,
                message: "OTP request not found".to_string(),
            }));
        }
    };

    let now = now_unix();
    
    // Check if already used or expired
    if otp_request.used {
        return Ok(Json(ZkVerifyResponse {
            verified: false,
            message: "OTP already used".to_string(),
        }));
    }
    
    if now > otp_request.expires_at {
        return Ok(Json(ZkVerifyResponse {
            verified: false,
            message: "OTP expired".to_string(),
        }));
    }

    // In a real implementation, we would verify the actual ZK proof here
    // For now, we'll simulate verification
    let is_valid = !payload.proof.is_empty();
    
    if is_valid {
        otp_request.used = true;
        Ok(Json(ZkVerifyResponse {
            verified: true,
            message: "ZK-OTP verified successfully".to_string(),
        }))
    } else {
        Ok(Json(ZkVerifyResponse {
            verified: false,
            message: "Invalid ZK proof".to_string(),
        }))
    }
}

/// Health check for ZK-OTP functionality
pub async fn zk_otp_health_check() -> &'static str {
    "ZK-OTP service OK"
}
