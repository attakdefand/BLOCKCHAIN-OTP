How the Blockchain OTP Works
OTP Generation:
User requests OTP through frontend
Backend generates 6-digit TOTP using secure random generation
OTP is hashed using Keccak256 with domain separation ("OTP:v1")
Request ID is generated and bound to user
Blockchain Integration:
Hashed OTP is stored on-chain via the OtpVerifier contract
Expiry time is set (typically 60 seconds)
Only authorized issuer can set OTPs
Verification Process:
User submits OTP through frontend
Backend validates format and attempts local verification
On-chain verification is performed by calling the smart contract
Contract compares hashed submitted OTP with stored hash
Attempts are tracked on-chain to prevent brute force attacks
Security Features:
One-time use enforcement
3-attempt limit enforced both off-chain and on-chain
60-second expiration
Emergency pause mechanism
Role-based access control (admin/issuer)
Domain separation in hashing
Multi-Chain Support
The system supports both EVM-compatible chains (Ethereum, Polygon, Arbitrum) and Solana:
EVM implementation uses ethers-rs for contract interaction
Solana implementation uses Solana SDK with PDA-based storage
Configuration in deployments.toml for multiple test networks
Additional Features
Anomaly Detection:
Tracks verification attempts
Generates alerts for suspicious activity
Implements rate limiting
Admin Functionality:
Contract pause/unpause
Issuer/admin key rotation
Emergency controls
Monitoring:
Security alerts
Attempt tracking
Audit logs via blockchain events