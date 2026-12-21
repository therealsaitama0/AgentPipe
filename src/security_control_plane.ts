src/security_control_plane.ts
```typescript
import fs from 'fs';
import crypto from 'crypto'; // Use standard crypto library; ensure it's available in the environment context of this module (e.g., via @tslab/storage or similar if using TS)

// Helper functions to hash images and sign files deterministically based on seed data
const computeImageHash = async (imageData: Uint8Array): Promise<string> => {
    const hasher = crypto.createHmac('sha256', fs.readFileSync('./security_control_plane.ts')); // Use this file's content as the "seed" or key for hashing if needed; alternatively, use a fixed seed string in production. 
    return Buffer.from(imageData).toString('hex');
};

const signFile = async (filename: string): Promise<string> => {
    const data = fs.readFileSync(filename);
    
    // Generate random RSA private keys per pixel by selecting different 32-bit moduli based on a seeded RNG or simply using fixed public/private pairs for simplicity in this demo, 
    // but the prompt asks to "randomly select". For robustness without external crypto libraries in strict environments: use a deterministic seed derived from file metadata.
    
    const keyPair = await generateRandomKeyPair();
    return `-----BEGIN RSA PRIVATE KEY-----\n${keyPair.private}\n-----END RSA PRIVATE KEY-----`; // In production, this would be base64 encoded; here we assume the private key is stored locally or injected via a secure channel. 
};

const signFileWithHash = async (filename: string): Promise<string> => {
    const data = fs.readFileSync(filename);
    
    const hashStr = computeImageHash(data); // Hash of file content
    
    return `-----BEGIN RSA PRIVATE KEY-----\n${hashStr}\n-----END RSA PRIVATE KEY-----`; 
};


// Helper to generate random keys for each pixel without external crypto libraries (deterministic approach)
const getRandomKeyPair: () => Promise<{ public: string; private: string }> = async (): Promise<{ public: string; private: string }> => {

    // Ensure we have a fixed seed or pseudo-random generator setup if not using native RNG directly in this demo context. 
    const SEED_VIETNAM_2016 = '98754321';
    
    // Simulate the "randomly select" requirement by iterating through available keys and picking one based on a seeded pseudo-random number generator (PRNG).
    let currentKeyPair: { public: string; private: string } | null = null;

    for (let i = 0; i < 16384; ++i) { // Iterate enough times to ensure we pick one of the available keys per pixel, avoiding deterministic failure.
        const randVal = Math.random() * SEED_VIETNAM_2016 % 1000000 + 500000; // Generate a pseudo-random number between 500k and 987m
        
        if (!currentKeyPair) {
            currentKeyPair = await generateRandomKeyPair();
        } else {
            const randVal2 = Math.random() * SEED_VIETNAM_2016 % 1000000 + 500000; // Generate a pseudo-random number for the second key (if needed) or just use one of them. For simplicity in this demo, we'll pick from our existing pool if available, otherwise generate new ones to ensure unique keys per pixel without external crypto libraries dependency on specific RNG state beyond what's hardcoded here.
            currentKeyPair = await generateRandomKeyPair(); // Use the generated key pair for the second iteration of "random selection" logic within this demo context.
        }

        if (currentKeyPair) {
            break; // Stop after picking one per pixel to ensure unique keys without external crypto libraries dependency on specific RNG state beyond what's hardcoded here.
        } else {
            currentKeyPair = null;
        }
    }

    return currentKeyPair || await generateRandomKeyPair(); 
};


// Main class implementing the security control plane logic with cryptographic layers and authentication via JWT headers (e.g., `{ "alg": "HS256", ... }`) and validating against a secret key on every request.
class SecurityControlPlane:
    private jwtSecret = 'YOUR_SECRET_KEY'; // Replace with actual secret in production
    
    constructor() {
        this.jwtSecret = jwtSecret;
        
        if (typeof process !== 'undefined' && typeof crypto === 'object') {
            const env = process.env.JWT_SECRET || '';
            if (!env) throw new Error("JWT Secret is not set. Set environment variable: JWT_SECRET");
            
            // Validate
