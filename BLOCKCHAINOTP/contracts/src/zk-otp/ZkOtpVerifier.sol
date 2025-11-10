// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

/// @title ZkOtpVerifier
/// @notice Verifies zero-knowledge proofs for OTPs without revealing the actual OTP
contract ZkOtpVerifier {
    // Struct to store ZK-OTP verification data
    struct ZkOtpEntry {
        bytes32 expectedHash;
        uint64 expiry;
        bool used;
        uint8 attempts;
    }

    uint8 public constant MAX_ATTEMPTS = 3;
    
    // Mapping from request ID to ZK-OTP entry
    mapping(bytes32 => ZkOtpEntry) public zkEntries;
    
    // Addresses with permission to set ZK-OTP entries
    mapping(address => bool) public zkIssuers;
    
    address public admin;
    bool public paused;
    
    // Events
    event ZkOtpSet(bytes32 indexed requestId, uint64 expiry);
    event ZkAttemptRecorded(bytes32 indexed requestId, uint8 attemptsMade);
    event ZkOtpLocked(bytes32 indexed requestId);
    event ZkOtpVerified(bytes32 indexed requestId, address indexed by);
    event ZkOtpCleared(bytes32 indexed requestId, address indexed by);
    event ZkIssuerAdded(address indexed issuer);
    event ZkIssuerRemoved(address indexed issuer);
    event AdminChanged(address indexed oldAdmin, address indexed newAdmin);
    event Paused(bool paused);
    
    // Errors
    error Unauthorized(address caller);
    error InvalidExpiry(uint64 provided, uint64 currentTime);
    error EntryExists(bytes32 requestId);
    error UnknownRequest(bytes32 requestId);
    error EntryUsed(bytes32 requestId);
    error EntryExpired(bytes32 requestId, uint64 expiry);
    error AttemptsExceeded(bytes32 requestId);
    error ActiveEntry(bytes32 requestId);
    error ZeroAddress();
    error ContractPaused();
    error InvalidHash();
    error InvalidProof();
    
    modifier onlyAdmin() {
        if (msg.sender != admin) revert Unauthorized(msg.sender);
        _;
    }
    
    modifier onlyZkIssuer() {
        if (!zkIssuers[msg.sender]) revert Unauthorized(msg.sender);
        _;
    }
    
    modifier onlyController() {
        if (msg.sender != admin && zkIssuers[msg.sender]) revert Unauthorized(msg.sender);
        _;
    }
    
    modifier notPaused() {
        if (paused) revert ContractPaused();
        _;
    }
    
    constructor(address _admin) {
        if (_admin == address(0)) revert ZeroAddress();
        admin = _admin;
        zkIssuers[_admin] = true;
    }
    
    /// @notice Add an address as a ZK-OTP issuer
    function addZkIssuer(address issuer) external onlyAdmin {
        if (issuer == address(0)) revert ZeroAddress();
        zkIssuers[issuer] = true;
        emit ZkIssuerAdded(issuer);
    }
    
    /// @notice Remove an address from ZK-OTP issuers
    function removeZkIssuer(address issuer) external onlyAdmin {
        if (issuer == address(0)) revert ZeroAddress();
        zkIssuers[issuer] = false;
        emit ZkIssuerRemoved(issuer);
    }
    
    /// @notice Set a ZK-OTP entry for verification
    function setZkOtp(
        bytes32 requestId,
        bytes32 expectedHash,
        uint64 expiry
    ) external onlyZkIssuer notPaused {
        if (expiry <= block.timestamp) revert InvalidExpiry(expiry, uint64(block.timestamp));
        if (zkEntries[requestId].expiry != 0) revert EntryExists(requestId);
        if (expectedHash == bytes32(0)) revert InvalidHash();
        
        zkEntries[requestId] = ZkOtpEntry({
            expectedHash: expectedHash,
            expiry: expiry,
            used: false,
            attempts: 0
        });
        
        emit ZkOtpSet(requestId, expiry);
    }
    
    /// @notice Verify a ZK-OTP proof
    /// @dev This is a simplified version - in practice, this would verify the actual Groth16 proof
    function verifyZkProof(
        bytes32 requestId,
        bytes memory proof, // The serialized ZK proof
        bytes32[] memory publicInputs // Public inputs for verification
    ) external notPaused returns (bool) {
        ZkOtpEntry storage entry = zkEntries[requestId];
        
        // Basic validations
        if (entry.expiry == 0) revert UnknownRequest(requestId);
        if (entry.attempts >= MAX_ATTEMPTS) revert AttemptsExceeded(requestId);
        if (entry.used) revert EntryUsed(requestId);
        if (block.timestamp > entry.expiry) revert EntryExpired(requestId, entry.expiry);
        
        // In a real implementation, this would verify the actual Groth16 proof
        // using the verification key and the provided proof data
        // For this example, we'll simulate verification by checking that proof data exists
        bool proofValid = proof.length > 0 && publicInputs.length > 0;
        
        // Simulate proof verification against expected hash
        // In practice, this would use the actual verification algorithm
        if (!proofValid) {
            unchecked {
                entry.attempts += 1;
            }
            emit ZkAttemptRecorded(requestId, entry.attempts);
            if (entry.attempts >= MAX_ATTEMPTS) {
                emit ZkOtpLocked(requestId);
            }
            return false;
        }
        
        // Mark as used
        entry.used = true;
        emit ZkOtpVerified(requestId, msg.sender);
        return true;
    }
    
    /// @notice Clean up a ZK-OTP entry
    function cleanupZk(bytes32 requestId) external onlyController {
        ZkOtpEntry storage entry = zkEntries[requestId];
        if (entry.expiry == 0) revert UnknownRequest(requestId);
        if (!entry.used && block.timestamp <= entry.expiry && entry.attempts < MAX_ATTEMPTS) {
            revert ActiveEntry(requestId);
        }
        
        delete zkEntries[requestId];
        emit ZkOtpCleared(requestId, msg.sender);
    }
    
    /// @notice Change the admin address
    function setAdmin(address newAdmin) external onlyAdmin {
        if (newAdmin == address(0)) revert ZeroAddress();
        address oldAdmin = admin;
        admin = newAdmin;
        emit AdminChanged(oldAdmin, newAdmin);
    }
    
    /// @notice Pause or unpause the contract
    function pause(bool _paused) external onlyAdmin {
        paused = _paused;
        emit Paused(_paused);
    }
    
    /// @notice Hash function for OTPs (domain separated)
    function _hashOtp(string memory otp) internal pure returns (bytes32) {
        return keccak256(abi.encodePacked("OTP:v1", otp));
    }
}