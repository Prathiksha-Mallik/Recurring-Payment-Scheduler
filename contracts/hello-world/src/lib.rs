#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Structure to store recurring payment details
#[contracttype]
#[derive(Clone)]
pub struct RecurringPayment {
    pub payment_id: u64,           // Unique payment ID
    pub payer: Address,            // Address of the payer
    pub recipient: Address,        // Address of the recipient
    pub amount: i128,              // Payment amount
    pub interval: u64,             // Payment interval in seconds
    pub next_payment: u64,         // Timestamp of next payment
    pub is_active: bool,           // Payment status
    pub description: String,       // Payment description (e.g., "Monthly Salary", "Netflix Subscription")
}

// Mapping payment_id to RecurringPayment
#[contracttype]
pub enum PaymentBook {
    Payment(u64)
}

// Counter for generating unique payment IDs
const PAYMENT_COUNT: Symbol = symbol_short!("PAY_CNT");

// Structure to track total payments statistics
#[contracttype]
#[derive(Clone)]
pub struct PaymentStats {
    pub total_payments: u64,       // Total payments created
    pub active_payments: u64,      // Currently active payments
    pub completed_payments: u64,   // Cancelled/completed payments
}

const STATS: Symbol = symbol_short!("STATS");

#[contract]
pub struct RecurringPaymentContract;

#[contractimpl]
impl RecurringPaymentContract {
    
    // Function 1: Create a new recurring payment schedule
    pub fn create_payment(
        env: Env, 
        payer: Address,
        recipient: Address,
        amount: i128,
        interval: u64,
        description: String
    ) -> u64 {
        // Verify payer authorization
        payer.require_auth();
        
        // Get and increment payment counter
        let mut payment_count: u64 = env.storage().instance().get(&PAYMENT_COUNT).unwrap_or(0);
        payment_count += 1;
        
        // Get current timestamp for next payment
        let current_time = env.ledger().timestamp();
        let next_payment_time = current_time + interval;
        
        // Create new recurring payment
        let new_payment = RecurringPayment {
            payment_id: payment_count,
            payer: payer.clone(),
            recipient: recipient.clone(),
            amount,
            interval,
            next_payment: next_payment_time,
            is_active: true,
            description,
        };
        
        // Update statistics
        let mut stats = Self::view_stats(env.clone());
        stats.total_payments += 1;
        stats.active_payments += 1;
        
        // Store payment and stats
        env.storage().instance().set(&PaymentBook::Payment(payment_count), &new_payment);
        env.storage().instance().set(&PAYMENT_COUNT, &payment_count);
        env.storage().instance().set(&STATS, &stats);
        
        env.storage().instance().extend_ttl(10000, 10000);
        
        log!(&env, "Recurring Payment Created with ID: {}", payment_count);
        payment_count
    }
    
    // Function 2: Execute payment (to be called when payment is due)
    pub fn execute_payment(env: Env, payment_id: u64) {
        let mut payment = Self::view_payment(env.clone(), payment_id);
        
        // Verify payment exists and is active
        if payment.payment_id == 0 || !payment.is_active {
            log!(&env, "Payment not found or inactive");
            panic!("Payment not found or inactive");
        }
        
        // Check if payment is due
        let current_time = env.ledger().timestamp();
        if current_time < payment.next_payment {
            log!(&env, "Payment not due yet");
            panic!("Payment not due yet");
        }
        
        // Verify payer authorization
        payment.payer.require_auth();
        
        // Update next payment time
        payment.next_payment = current_time + payment.interval;
        
        // Store updated payment
        env.storage().instance().set(&PaymentBook::Payment(payment_id), &payment);
        env.storage().instance().extend_ttl(10000, 10000);
        
        log!(&env, "Payment ID: {} executed successfully. Next payment at: {}", payment_id, payment.next_payment);
    }
    
    // Function 3: Cancel recurring payment
    pub fn cancel_payment(env: Env, payment_id: u64) {
        let mut payment = Self::view_payment(env.clone(), payment_id);
        
        // Verify payment exists and is active
        if payment.payment_id == 0 || !payment.is_active {
            log!(&env, "Payment not found or already cancelled");
            panic!("Payment not found or already cancelled");
        }
        
        // Verify payer authorization
        payment.payer.require_auth();
        
        // Deactivate payment
        payment.is_active = false;
        
        // Update statistics
        let mut stats = Self::view_stats(env.clone());
        stats.active_payments -= 1;
        stats.completed_payments += 1;
        
        // Store updated payment and stats
        env.storage().instance().set(&PaymentBook::Payment(payment_id), &payment);
        env.storage().instance().set(&STATS, &stats);
        env.storage().instance().extend_ttl(10000, 10000);
        
        log!(&env, "Payment ID: {} cancelled successfully", payment_id);
    }
    
    // Function 4: View payment details
    pub fn view_payment(env: Env, payment_id: u64) -> RecurringPayment {
        let key = PaymentBook::Payment(payment_id);
        
        env.storage().instance().get(&key).unwrap_or(RecurringPayment {
            payment_id: 0,
            payer: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA")),
            recipient: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA")),
            amount: 0,
            interval: 0,
            next_payment: 0,
            is_active: false,
            description: String::from_str(&env, "Not_Found"),
        })
    }
    
    // View overall payment statistics
    pub fn view_stats(env: Env) -> PaymentStats {
        env.storage().instance().get(&STATS).unwrap_or(PaymentStats {
            total_payments: 0,
            active_payments: 0,
            completed_payments: 0,
        })
    }
}