#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, symbol_short, Address};

// Structure to track individual donations
#[contracttype]
#[derive(Clone)]
pub struct Donation {
    pub donor: Address,
    pub amount: u64,
    pub charity_name: String,
    pub timestamp: u64,
    pub allocated: bool,
}

// Structure to track allocation of funds
#[contracttype]
#[derive(Clone)]
pub struct AllocationRecord {
    pub donation_id: u64,
    pub recipient: String,
    pub amount: u64,
    pub purpose: String,
    pub timestamp: u64,
}

// Mapping donation ID to donation details
#[contracttype]
pub enum DonationBook {
    Donation(u64)
}

// Mapping allocation ID to allocation details
#[contracttype]
pub enum AllocationBook {
    Allocation(u64)
}

// Counter for donation IDs
const DONATION_COUNT: Symbol = symbol_short!("D_COUNT");
// Counter for allocation IDs
const ALLOCATION_COUNT: Symbol = symbol_short!("A_COUNT");

#[contract]
pub struct CharityDonationContract;

#[contractimpl]
impl CharityDonationContract {
    
    // Function 1: Record a new donation
    pub fn donate(env: Env, donor: Address, amount: u64, charity_name: String) -> u64 {
        // Authenticate donor
        donor.require_auth();
        
        // Get and increment donation counter
        let mut donation_count: u64 = env.storage().instance().get(&DONATION_COUNT).unwrap_or(0);
        donation_count += 1;
        
        // Get current timestamp
        let timestamp = env.ledger().timestamp();
        
        // Create donation record
        let donation = Donation {
            donor: donor.clone(),
            amount,
            charity_name: charity_name.clone(),
            timestamp,
            allocated: false,
        };
        
        // Store donation
        env.storage().instance().set(&DonationBook::Donation(donation_count), &donation);
        env.storage().instance().set(&DONATION_COUNT, &donation_count);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Donation recorded with ID: {}", donation_count);
        donation_count
    }
    
    // Function 2: Allocate funds from a donation
    pub fn allocate_funds(env: Env, donation_id: u64, recipient: String, purpose: String) -> u64 {
        // Get donation record
        let mut donation = Self::view_donation(env.clone(), donation_id);
        
        // Verify donation exists and is not already allocated
        if donation.amount == 0 {
            log!(&env, "Donation not found!");
            panic!("Donation not found!");
        }
        
        if donation.allocated {
            log!(&env, "Funds already allocated!");
            panic!("Funds already allocated!");
        }
        
        // Get and increment allocation counter
        let mut allocation_count: u64 = env.storage().instance().get(&ALLOCATION_COUNT).unwrap_or(0);
        allocation_count += 1;
        
        // Get current timestamp
        let timestamp = env.ledger().timestamp();
        
        // Create allocation record
        let allocation = AllocationRecord {
            donation_id,
            recipient: recipient.clone(),
            amount: donation.amount,
            purpose: purpose.clone(),
            timestamp,
        };
        
        // Mark donation as allocated
        donation.allocated = true;
        
        // Store updated records
        env.storage().instance().set(&DonationBook::Donation(donation_id), &donation);
        env.storage().instance().set(&AllocationBook::Allocation(allocation_count), &allocation);
        env.storage().instance().set(&ALLOCATION_COUNT, &allocation_count);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Funds allocated with Allocation ID: {}", allocation_count);
        allocation_count
    }
    
    // Function 3: View donation details by ID
    pub fn view_donation(env: Env, donation_id: u64) -> Donation {
        let key = DonationBook::Donation(donation_id);
        
        env.storage().instance().get(&key).unwrap_or(Donation {
            donor: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
            amount: 0,
            charity_name: String::from_str(&env, "Not_Found"),
            timestamp: 0,
            allocated: false,
        })
    }
    
    // Function 4: View allocation details by ID
    pub fn view_allocation(env: Env, allocation_id: u64) -> AllocationRecord {
        let key = AllocationBook::Allocation(allocation_id);
        
        env.storage().instance().get(&key).unwrap_or(AllocationRecord {
            donation_id: 0,
            recipient: String::from_str(&env, "Not_Found"),
            amount: 0,
            purpose: String::from_str(&env, "Not_Found"),
            timestamp: 0,
        })
    }
}           