#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, Address, symbol_short};

// Structure to store carbon credit information
#[contracttype]
#[derive(Clone)]
pub struct CarbonCredit {
    pub credit_id: u64,
    pub owner: Address,
    pub amount: u64,        // Amount of carbon credits in tons
    pub price_per_ton: u64, // Price per ton in stroops
    pub is_listed: bool,    // Whether the credit is listed for sale
}

// Counter for generating unique credit IDs
const CREDIT_COUNTER: Symbol = symbol_short!("CR_COUNT");

// Mapping credit_id to CarbonCredit
#[contracttype]
pub enum CreditBook {
    Credit(u64)
}

// Platform statistics
#[contracttype]
#[derive(Clone)]
pub struct PlatformStats {
    pub total_credits: u64,
    pub total_trades: u64,
    pub total_volume: u64, // Total carbon credits traded
}

const STATS: Symbol = symbol_short!("STATS");

#[contract]
pub struct CarbonCreditContract;

#[contractimpl]
impl CarbonCreditContract {
    
    // Function to mint/register new carbon credits
    pub fn mint_credits(env: Env, owner: Address, amount: u64, price_per_ton: u64) -> u64 {
        owner.require_auth();
        
        let mut credit_counter: u64 = env.storage().instance().get(&CREDIT_COUNTER).unwrap_or(0);
        credit_counter += 1;
        
        let new_credit = CarbonCredit {
            credit_id: credit_counter,
            owner: owner.clone(),
            amount,
            price_per_ton,
            is_listed: false,
        };
        
        // Store the credit
        env.storage().instance().set(&CreditBook::Credit(credit_counter), &new_credit);
        env.storage().instance().set(&CREDIT_COUNTER, &credit_counter);
        
        // Update platform stats
        let mut stats = Self::get_platform_stats(env.clone());
        stats.total_credits += amount;
        env.storage().instance().set(&STATS, &stats);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Carbon credits minted - ID: {}, Amount: {} tons", credit_counter, amount);
        credit_counter
    }
    
    // Function to list credits for sale
    pub fn list_for_sale(env: Env, credit_id: u64, price_per_ton: u64) {
        let mut credit = Self::get_credit(env.clone(), credit_id);
        
        credit.owner.require_auth();
        
        if credit.credit_id == 0 {
            panic!("Credit not found");
        }
        
        credit.is_listed = true;
        credit.price_per_ton = price_per_ton;
        
        env.storage().instance().set(&CreditBook::Credit(credit_id), &credit);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Credit ID {} listed for sale at {} per ton", credit_id, price_per_ton);
    }
    
    // Function to buy carbon credits
    pub fn buy_credits(env: Env, credit_id: u64, buyer: Address) {
        buyer.require_auth();
        
        let mut credit = Self::get_credit(env.clone(), credit_id);
        
        if credit.credit_id == 0 {
            panic!("Credit not found");
        }
        
        if !credit.is_listed {
            panic!("Credit is not listed for sale");
        }
        
        if credit.owner == buyer {
            panic!("Cannot buy your own credits");
        }
        
        // Transfer ownership
        credit.owner = buyer.clone();
        credit.is_listed = false;
        
        env.storage().instance().set(&CreditBook::Credit(credit_id), &credit);
        
        // Update platform stats
        let mut stats = Self::get_platform_stats(env.clone());
        stats.total_trades += 1;
        stats.total_volume += credit.amount;
        env.storage().instance().set(&STATS, &stats);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Credit ID {} purchased by buyer", credit_id);
    }
    
    // Function to get credit details
    pub fn get_credit(env: Env, credit_id: u64) -> CarbonCredit {
        env.storage().instance().get(&CreditBook::Credit(credit_id)).unwrap_or(CarbonCredit {
            credit_id: 0,
            owner: Address::from_string(&soroban_sdk::String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            amount: 0,
            price_per_ton: 0,
            is_listed: false,
        })
    }
    
    // Function to get platform statistics
    pub fn get_platform_stats(env: Env) -> PlatformStats {
        env.storage().instance().get(&STATS).unwrap_or(PlatformStats {
            total_credits: 0,
            total_trades: 0,
            total_volume: 0,
        })
    }
}