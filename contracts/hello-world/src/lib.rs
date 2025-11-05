#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, BytesN, symbol_short};

// Structure to store document proof information
#[contracttype]
#[derive(Clone)]
pub struct DocumentProof {
    pub doc_hash: BytesN<32>,      // SHA-256 hash of the document
    pub timestamp: u64,             // Time when proof was registered
    pub owner: String,              // Owner/submitter identifier
    pub description: String,        // Optional description
    pub exists: bool                // Flag to check if proof exists
}

// Enum for mapping document hash to its proof
#[contracttype]
pub enum ProofBook {
    Proof(BytesN<32>)
}

// Symbol for tracking total registered proofs
const TOTAL_PROOFS: Symbol = symbol_short!("T_PROOFS");

#[contract]
pub struct ProofOfExistenceContract;

#[contractimpl]
impl ProofOfExistenceContract {
    
    /// Register a new document proof with timestamp
    /// Returns true if successfully registered, false if already exists
    pub fn register_proof(
        env: Env, 
        doc_hash: BytesN<32>, 
        owner: String, 
        description: String
    ) -> bool {
        
        // Check if proof already exists
        let existing_proof = Self::get_proof(env.clone(), doc_hash.clone());
        
        if existing_proof.exists {
            log!(&env, "Document proof already exists!");
            return false;
        }
        
        // Get current timestamp from ledger
        let timestamp = env.ledger().timestamp();
        
        // Create new document proof
        let proof = DocumentProof {
            doc_hash: doc_hash.clone(),
            timestamp,
            owner,
            description,
            exists: true
        };
        
        // Store the proof
        env.storage().instance().set(&ProofBook::Proof(doc_hash.clone()), &proof);
        
        // Update total proof count
        let mut total: u64 = env.storage().instance().get(&TOTAL_PROOFS).unwrap_or(0);
        total += 1;
        env.storage().instance().set(&TOTAL_PROOFS, &total);
        
        // Extend storage TTL
        env.storage().instance().extend_ttl(17280, 17280); // ~30 days
        
        log!(&env, "Document proof registered successfully at timestamp: {}", timestamp);
        true
    }
    
    /// Retrieve proof information for a document hash
    pub fn get_proof(env: Env, doc_hash: BytesN<32>) -> DocumentProof {
        let key = ProofBook::Proof(doc_hash.clone());
        
        env.storage().instance().get(&key).unwrap_or(DocumentProof {
            doc_hash: doc_hash.clone(),
            timestamp: 0,
            owner: String::from_str(&env, "Not_Found"),
            description: String::from_str(&env, "Not_Found"),
            exists: false
        })
    }
    
    /// Verify if a document exists and return its timestamp
    /// Returns timestamp if exists, 0 if not found
    pub fn verify_existence(env: Env, doc_hash: BytesN<32>) -> u64 {
        let proof = Self::get_proof(env.clone(), doc_hash);
        
        if proof.exists {
            log!(&env, "Document exists! Registered at: {}", proof.timestamp);
            proof.timestamp
        } else {
            log!(&env, "Document proof not found");
            0
        }
    }
    
    /// Get total number of registered proofs
    pub fn get_total_proofs(env: Env) -> u64 {
        env.storage().instance().get(&TOTAL_PROOFS).unwrap_or(0)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{Env, String, BytesN};

    #[test]
    fn test_register_and_verify() {
        let env = Env::default();
        let contract_id = env.register_contract(None, ProofOfExistenceContract);
        let client = ProofOfExistenceContractClient::new(&env, &contract_id);
        
        // Create a sample document hash
        let doc_hash = BytesN::from_array(&env, &[1u8; 32]);
        let owner = String::from_str(&env, "Alice");
        let description = String::from_str(&env, "Test Document");
        
        // Register proof
        let result = client.register_proof(&doc_hash, &owner, &description);
        assert_eq!(result, true);
        
        // Verify existence
        let timestamp = client.verify_existence(&doc_hash);
        assert!(timestamp > 0);
        
        // Try to register again (should fail)
        let result2 = client.register_proof(&doc_hash, &owner, &description);
        assert_eq!(result2, false);
    }
}