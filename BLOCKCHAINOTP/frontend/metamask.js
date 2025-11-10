// MetaMask integration JavaScript bridge
// This file will be included in the HTML to provide MetaMask functionality

// Function to safely get the MetaMask provider when multiple providers are injected
function getMetaMaskProvider() {
    const eth = window.ethereum;
    if (!eth) return null;

    if (Array.isArray(eth.providers)) {
        const mm = eth.providers.find((p) => p && p.isMetaMask);
        if (mm) {
            return mm;
        }
    }

    if (eth.isMetaMask) {
        return eth;
    }

    return null;
}

// Function to connect to MetaMask
async function connectToMetaMask() {
    // Check if MetaMask is installed
    const provider = getMetaMaskProvider();
    if (!provider) {
        throw new Error('MetaMask is not installed. Please install MetaMask to continue.');
    }
    if (typeof provider.request !== 'function') {
        throw new Error('MetaMask provider API missing request(). Please update MetaMask.');
    }

    try {
        // Request accounts
        const accounts = await provider.request({ method: 'eth_requestAccounts' });
        
        // Get the first account
        const account = accounts && accounts.length ? accounts[0] : null;
        if (!account) {
            throw new Error('No accounts returned from MetaMask.');
        }
        
        // Get the current chain ID (EIP-1193)
        let chainId = '0x0';
        try {
            chainId = await provider.request({ method: 'eth_chainId' });
        } catch (networkError) {
            console.warn('Could not get chainId via eth_chainId:', networkError);
        }
        
        // Return account and network information
        return {
            account: account,
            network: chainId
        };
    } catch (error) {
        // User rejected the request or other error occurred
        console.error('MetaMask connection error:', error);
        
        // Handle specific error cases
        if (error && error.message) {
            if (error.message.includes('disconnected port object')) {
                throw new Error('MetaMask connection lost. Please refresh the page and try again.');
            } else if (error.code === 4001) {
                throw new Error('MetaMask connection rejected by user.');
            } else if (error.message.includes('already processing')) {
                throw new Error('MetaMask is busy processing another request. Please try again.');
            } else if (error.message.includes('addListener is not a function')) {
                throw new Error('MetaMask API compatibility issue. Possible multiple wallet providers detected. Disable other wallets or select MetaMask as default and refresh.');
            }
        }
        
        // Generic error message
        const errorMessage = (error && error.message) ? error.message : 'Unknown error occurred';
        throw new Error('Failed to connect to MetaMask: ' + errorMessage);
    }
}

// Function to check if MetaMask is connected
async function isMetaMaskConnected() {
    if (typeof window.ethereum === 'undefined') {
        return false;
    }
    
    try {
        const accounts = await window.ethereum.request({ method: 'eth_accounts' });
        return accounts && accounts.length > 0;
    } catch (error) {
        console.error('Error checking MetaMask connection:', error);
        return false;
    }
}

// Function to get current account
async function getCurrentAccount() {
    if (typeof window.ethereum === 'undefined') {
        throw new Error('MetaMask is not installed');
    }
    
    try {
        const accounts = await window.ethereum.request({ method: 'eth_accounts' });
        return (accounts && accounts.length > 0) ? accounts[0] : null;
    } catch (error) {
        console.error('Error getting MetaMask account:', error);
        const errorMessage = (error && error.message) ? error.message : 'Unknown error occurred';
        throw new Error('Failed to get account: ' + errorMessage);
    }
}

// Function to sign a message with MetaMask
async function signMessage(message, account) {
    if (typeof window.ethereum === 'undefined') {
        throw new Error('MetaMask is not installed');
    }
    
    try {
        const signature = await window.ethereum.request({
            method: 'personal_sign',
            params: [message, account]
        });
        
        return signature;
    } catch (error) {
        console.error('Error signing message with MetaMask:', error);
        
        if (error && error.code === 4001) {
            throw new Error('Message signing rejected by user.');
        }
        
        const errorMessage = (error && error.message) ? error.message : 'Unknown error occurred';
        throw new Error('Failed to sign message: ' + errorMessage);
    }
}

// Expose functions to global scope for WebAssembly to access
window.connectToMetaMask = connectToMetaMask;
window.isMetaMaskConnected = isMetaMaskConnected;
window.getCurrentAccount = getCurrentAccount;
window.signMessage = signMessage;

// Also expose as global functions for debugging
window.connectToMetaMaskDebug = async function() {
    try {
        console.log("Attempting to connect to MetaMask...");
        const result = await connectToMetaMask();
        console.log("MetaMask connection result:", result);
        return result;
    } catch (error) {
        console.error("MetaMask connection error:", error);
        throw error;
    }
};

// Listen for account changes - with comprehensive error handling
if (typeof window.ethereum !== 'undefined') {
    try {
        const provider = getMetaMaskProvider();
        // Safely check if event listeners are supported
        if (provider && typeof provider.on === 'function') {
            // Use try-catch for each listener to prevent one failure from breaking others
            try {
                provider.on('accountsChanged', function (accounts) {
                    try {
                        window.dispatchEvent(new CustomEvent('metamaskAccountsChanged', {
                            detail: { accounts: accounts }
                        }));
                    } catch (eventError) {
                        console.warn('Error dispatching accountsChanged event:', eventError);
                    }
                });
            } catch (listenerError) {
                console.warn('Could not set up accountsChanged listener:', listenerError);
            }
            
            try {
                provider.on('chainChanged', function (chainId) {
                    try {
                        window.dispatchEvent(new CustomEvent('metamaskChainChanged', {
                            detail: { chainId: chainId }
                        }));
                    } catch (eventError) {
                        console.warn('Error dispatching chainChanged event:', eventError);
                    }
                });
            } catch (listenerError) {
                console.warn('Could not set up chainChanged listener:', listenerError);
            }
        } else {
            console.warn('MetaMask event listener API not fully available');
        }
    } catch (setupError) {
        console.warn('Could not set up MetaMask event listeners:', setupError);
    }
}

console.log('MetaMask integration loaded');
