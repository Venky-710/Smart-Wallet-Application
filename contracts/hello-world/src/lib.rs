#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, Symbol, symbol_short};

// Structure to store wallet information
#[contracttype]
#[derive(Clone)]
pub struct WalletInfo {
    pub owner: Address,
    pub balance: i128,
    pub created_at: u64,
    pub is_active: bool,
}

// Mapping wallet owner address to wallet data
#[contracttype]
pub enum WalletBook {
    Wallet(Address)
}

// Symbol for tracking total wallets created
const TOTAL_WALLETS: Symbol = symbol_short!("T_WALLET");

#[contract]
pub struct SimpleWalletContract;

#[contractimpl]
impl SimpleWalletContract {

    // Function to create a new wallet for a user
    pub fn create_wallet(env: Env, owner: Address) -> bool {
        owner.require_auth();
        
        // Check if wallet already exists
        let existing_wallet = Self::get_wallet(env.clone(), owner.clone());
        
        if existing_wallet.is_active {
            log!(&env, "Wallet already exists for this address");
            panic!("Wallet already exists!");
        }
        
        let timestamp = env.ledger().timestamp();
        
        // Create new wallet with zero balance
        let new_wallet = WalletInfo {
            owner: owner.clone(),
            balance: 0,
            created_at: timestamp,
            is_active: true,
        };
        
        // Store wallet data
        env.storage().instance().set(&WalletBook::Wallet(owner.clone()), &new_wallet);
        
        // Update total wallet count
        let mut total: u64 = env.storage().instance().get(&TOTAL_WALLETS).unwrap_or(0);
        total += 1;
        env.storage().instance().set(&TOTAL_WALLETS, &total);
        
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Wallet created successfully for address");
        true
    }

    // Function to deposit XLM into wallet
    pub fn deposit(env: Env, owner: Address, amount: i128) {
        owner.require_auth();
        
        if amount <= 0 {
            log!(&env, "Deposit amount must be positive");
            panic!("Invalid deposit amount!");
        }
        
        let mut wallet = Self::get_wallet(env.clone(), owner.clone());
        
        if !wallet.is_active {
            log!(&env, "Wallet does not exist");
            panic!("Wallet not found!");
        }
        
        // Update balance
        wallet.balance += amount;
        
        // Store updated wallet
        env.storage().instance().set(&WalletBook::Wallet(owner.clone()), &wallet);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Deposit successful. New balance: {}", wallet.balance);
    }

    // Function to withdraw XLM from wallet
    pub fn withdraw(env: Env, owner: Address, amount: i128) {
        owner.require_auth();
        
        if amount <= 0 {
            log!(&env, "Withdrawal amount must be positive");
            panic!("Invalid withdrawal amount!");
        }
        
        let mut wallet = Self::get_wallet(env.clone(), owner.clone());
        
        if !wallet.is_active {
            log!(&env, "Wallet does not exist");
            panic!("Wallet not found!");
        }
        
        if wallet.balance < amount {
            log!(&env, "Insufficient balance");
            panic!("Insufficient funds!");
        }
        
        // Update balance
        wallet.balance -= amount;
        
        // Store updated wallet
        env.storage().instance().set(&WalletBook::Wallet(owner.clone()), &wallet);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Withdrawal successful. New balance: {}", wallet.balance);
    }

    // Function to get wallet information
    pub fn get_wallet(env: Env, owner: Address) -> WalletInfo {
        let key = WalletBook::Wallet(owner.clone());
        
        env.storage().instance().get(&key).unwrap_or(WalletInfo {
            owner: owner,
            balance: 0,
            created_at: 0,
            is_active: false,
        })
    }

    // Function to get total number of wallets created
    pub fn get_total_wallets(env: Env) -> u64 {
        env.storage().instance().get(&TOTAL_WALLETS).unwrap_or(0)
    }
}