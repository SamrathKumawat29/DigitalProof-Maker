#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, String};

#[contracttype]
#[derive(Clone)]
pub struct Proof {
    pub id: u64,
    pub owner: Address,
    pub hash: String,
    pub timestamp: u64,
}

#[contracttype]
pub enum ProofKey {
    Count,
    Record(u64),
}

#[contract]
pub struct DigitalProofMaker;

#[contractimpl]
impl DigitalProofMaker {
    pub fn create_proof(env: Env, owner: Address, hash: String) -> u64 {
        // Load and increment proof counter safely
        let mut count: u64 = env.storage().instance().get(&ProofKey::Count).unwrap_or(0);
        count = count.saturating_add(1);
        env.storage().instance().set(&ProofKey::Count, &count);

        // Create the proof entry
        let proof = Proof {
            id: count,
            owner,
            hash,
            timestamp: env.ledger().timestamp(),
        };

        // Store using typed key
        env.storage().instance().set(&ProofKey::Record(count), &proof);

        count
    }

    pub fn view_proof(env: Env, id: u64) -> Proof {
        env.storage()
            .instance()
            .get(&ProofKey::Record(id))
            .expect("proof not found")
    }
}
