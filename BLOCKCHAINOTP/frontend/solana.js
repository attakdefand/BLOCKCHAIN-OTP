// Solana Phantom wallet integration JavaScript bridge
// This file will be included in the HTML to provide Phantom wallet functionality

// Function to connect to Phantom wallet
async function connectToPhantom() {
    // Check if Phantom is installed
    if (typeof window.solana === 'undefined' || !window.solana.isPhantom) {
        throw new Error('Phantom wallet is not installed. Please install Phantom to continue.');
    }

    try {
        // Try to connect or get existing connection
        let publicKeyStr = '';
        
        if (window.solana.isConnected) {
            // Already connected
            publicKeyStr = window.solana.publicKey.toString();
        } else {
            // Try to connect
            const response = await window.solana.connect();
            publicKeyStr = response.publicKey.toString();
        }
        
        // Return account information
        return {
            account: publicKeyStr,
            network: 'solana'
        };
    } catch (error) {
        // User rejected the request or other error occurred
        console.error('Phantom connection error:', error);
        
        // Handle specific error cases
        if (error && error.message) {
            if (error.message.includes('disconnected port object')) {
                throw new Error('Phantom connection lost. Please refresh the page and try again.');
            } else if (error.message.includes('User rejected the request')) {
                throw new Error('Phantom connection rejected by user.');
            } else if (error.message.includes('addListener is not a function')) {
                throw new Error('Phantom API compatibility issue. Please try these steps: 1) Update Phantom to latest version, 2) Refresh the page, 3) Clear browser cache, 4) Disable other wallet extensions.');
            }
        }
        
        // Generic error message
        const errorMessage = (error && error.message) ? error.message : 'Unknown error occurred';
        throw new Error('Failed to connect to Phantom: ' + errorMessage);
    }
}

// Function to check if Phantom is connected
async function isPhantomConnected() {
    if (typeof window.solana === 'undefined' || !window.solana.isPhantom) {
        return false;
    }
    
    try {
        return window.solana.isConnected || false;
    } catch (error) {
        console.error('Error checking Phantom connection:', error);
        return false;
    }
}

// Function to get current account
async function getPhantomAccount() {
    if (typeof window.solana === 'undefined' || !window.solana.isPhantom) {
        throw new Error('Phantom wallet is not installed');
    }
    
    try {
        if (window.solana.isConnected) {
            return window.solana.publicKey.toString();
        }
        return null;
    } catch (error) {
        console.error('Error getting Phantom account:', error);
        const errorMessage = (error && error.message) ? error.message : 'Unknown error occurred';
        throw new Error('Failed to get account: ' + errorMessage);
    }
}

// Function to sign a message with Phantom
async function signPhantomMessage(message) {
    if (typeof window.solana === 'undefined' || !window.solana.isPhantom) {
        throw new Error('Phantom wallet is not installed');
    }
    
    if (!window.solana.isConnected) {
        throw new Error('Phantom wallet is not connected');
    }
    
    try {
        const encodedMessage = new TextEncoder().encode(message);
        const signedMessage = await window.solana.signMessage(encodedMessage, 'utf8');
        
        return {
            signature: Array.from(signedMessage.signature),
            publicKey: signedMessage.publicKey.toString()
        };
    } catch (error) {
        console.error('Error signing message with Phantom:', error);
        
        if (error && error.message && error.message.includes('User rejected the request')) {
            throw new Error('Message signing rejected by user.');
        }
        
        const errorMessage = (error && error.message) ? error.message : 'Unknown error occurred';
        throw new Error('Failed to sign message: ' + errorMessage);
    }
}

// Expose functions to global scope for WebAssembly to access
window.connectToPhantom = connectToPhantom;
window.isPhantomConnected = isPhantomConnected;
window.getPhantomAccount = getPhantomAccount;
window.signPhantomMessage = signPhantomMessage;

// Also expose as global functions for debugging
window.connectToPhantomDebug = async function() {
    try {
        console.log("Attempting to connect to Phantom...");
        const result = await connectToPhantom();
        console.log("Phantom connection result:", result);
        return result;
    } catch (error) {
        console.error("Phantom connection error:", error);
        throw error;
    }
};

// Listen for account changes - with comprehensive error handling
if (typeof window.solana !== 'undefined' && window.solana.isPhantom) {
    try {
        // Safely check if event listeners are supported
        if (window.solana && typeof window.solana.on === 'function') {
            try {
                window.solana.on('accountChanged', function (publicKey) {
                    try {
                        window.dispatchEvent(new CustomEvent('phantomAccountsChanged', {
                            detail: { publicKey: publicKey ? publicKey.toString() : null }
                        }));
                    } catch (eventError) {
                        console.warn('Error dispatching accountChanged event:', eventError);
                    }
                });
            } catch (listenerError) {
                console.warn('Could not set up accountChanged listener:', listenerError);
            }
        } else {
            console.warn('Phantom event listener API not fully available');
        }
    } catch (setupError) {
        console.warn('Could not set up Phantom event listeners:', setupError);
    }
}

console.log('Phantom wallet integration loaded');