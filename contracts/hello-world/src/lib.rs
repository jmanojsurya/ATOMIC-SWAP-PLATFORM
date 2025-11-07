#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, Symbol, symbol_short};

// Enum to represent swap status
#[contracttype]
#[derive(Clone, PartialEq)]
pub enum SwapStatus {
    Initiated,
    Completed,
    Refunded,
}

// Structure to store atomic swap details
#[contracttype]
#[derive(Clone)]
pub struct AtomicSwap {
    pub swap_id: u64,
    pub initiator: Address,
    pub participant: Address,
    pub amount: i128,
    pub hash_lock: Symbol,
    pub time_lock: u64,
    pub status: SwapStatus,
}

// Mapping swap_id to AtomicSwap
#[contracttype]
pub enum SwapBook {
    Swap(u64),
}

// Counter for generating unique swap IDs
const SWAP_COUNTER: Symbol = symbol_short!("SWAP_CNT");

#[contract]
pub struct AtomicSwapContract;

#[contractimpl]
impl AtomicSwapContract {
    
    /// Initiates a new atomic swap
    /// Returns the unique swap_id
    pub fn initiate_swap(
        env: Env,
        initiator: Address,
        participant: Address,
        amount: i128,
        hash_lock: Symbol,
        time_lock: u64,
    ) -> u64 {
        // Require initiator authorization
        initiator.require_auth();
        
        // Get and increment swap counter
        let mut swap_count: u64 = env.storage().instance().get(&SWAP_COUNTER).unwrap_or(0);
        swap_count += 1;
        
        // Get current timestamp
        let current_time = env.ledger().timestamp();
        
        // Validate time_lock is in the future
        if time_lock <= current_time {
            log!(&env, "Time lock must be in the future");
            panic!("Invalid time lock");
        }
        
        // Create new swap
        let new_swap = AtomicSwap {
            swap_id: swap_count,
            initiator: initiator.clone(),
            participant: participant.clone(),
            amount,
            hash_lock: hash_lock.clone(),
            time_lock,
            status: SwapStatus::Initiated,
        };
        
        // Store the swap
        env.storage().instance().set(&SwapBook::Swap(swap_count), &new_swap);
        env.storage().instance().set(&SWAP_COUNTER, &swap_count);
        
        // Extend storage TTL
        env.storage().instance().extend_ttl(17280, 17280); // ~30 days
        
        log!(&env, "Atomic swap initiated with ID: {}", swap_count);
        swap_count
    }
    
    /// Completes the swap by revealing the secret
    /// Only participant can complete the swap before time_lock expires
    pub fn complete_swap(env: Env, swap_id: u64, secret: Symbol, participant: Address) {
        // Require participant authorization
        participant.require_auth();
        
        // Retrieve swap
        let mut swap = Self::view_swap(env.clone(), swap_id);
        
        // Validate swap exists
        if swap.swap_id == 0 {
            log!(&env, "Swap not found");
            panic!("Swap does not exist");
        }
        
        // Validate swap status
        if swap.status != SwapStatus::Initiated {
            log!(&env, "Swap is not in initiated status");
            panic!("Invalid swap status");
        }
        
        // Validate participant
        if swap.participant != participant {
            log!(&env, "Unauthorized participant");
            panic!("Only participant can complete swap");
        }
        
        // Check time lock hasn't expired
        let current_time = env.ledger().timestamp();
        if current_time >= swap.time_lock {
            log!(&env, "Time lock has expired");
            panic!("Time lock expired");
        }
        
        // Validate secret matches hash_lock (simplified validation)
        if secret != swap.hash_lock {
            log!(&env, "Invalid secret provided");
            panic!("Secret does not match hash lock");
        }
        
        // Update swap status
        swap.status = SwapStatus::Completed;
        
        // Store updated swap
        env.storage().instance().set(&SwapBook::Swap(swap_id), &swap);
        env.storage().instance().extend_ttl(17280, 17280);
        
        log!(&env, "Swap {} completed successfully", swap_id);
    }
    
    /// Refunds the swap after time_lock expires
    /// Only initiator can refund after time_lock
    pub fn refund_swap(env: Env, swap_id: u64, initiator: Address) {
        // Require initiator authorization
        initiator.require_auth();
        
        // Retrieve swap
        let mut swap = Self::view_swap(env.clone(), swap_id);
        
        // Validate swap exists
        if swap.swap_id == 0 {
            log!(&env, "Swap not found");
            panic!("Swap does not exist");
        }
        
        // Validate swap status
        if swap.status != SwapStatus::Initiated {
            log!(&env, "Swap is not in initiated status");
            panic!("Invalid swap status");
        }
        
        // Validate initiator
        if swap.initiator != initiator {
            log!(&env, "Unauthorized initiator");
            panic!("Only initiator can refund swap");
        }
        
        // Check time lock has expired
        let current_time = env.ledger().timestamp();
        if current_time < swap.time_lock {
            log!(&env, "Time lock has not expired yet");
            panic!("Cannot refund before time lock expiry");
        }
        
        // Update swap status
        swap.status = SwapStatus::Refunded;
        
        // Store updated swap
        env.storage().instance().set(&SwapBook::Swap(swap_id), &swap);
        env.storage().instance().extend_ttl(17280, 17280);
        
        log!(&env, "Swap {} refunded successfully", swap_id);
    }
    
    /// View swap details by swap_id
    pub fn view_swap(env: Env, swap_id: u64) -> AtomicSwap {
        let key = SwapBook::Swap(swap_id);
        
        env.storage().instance().get(&key).unwrap_or(AtomicSwap {
            swap_id: 0,
            initiator: Address::from_string(&soroban_sdk::String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            participant: Address::from_string(&soroban_sdk::String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            amount: 0,
            hash_lock: symbol_short!("NOTFOUND"),
            time_lock: 0,
            status: SwapStatus::Refunded,
        })
    }
}