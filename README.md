# Recurring Payment Scheduler

## Project Title
**Recurring Payment Scheduler Smart Contract**

## Project Description
The Recurring Payment Scheduler is a blockchain-based smart contract built on the Stellar network using Soroban SDK. This system automates recurring payments such as subscriptions, salaries, rent payments, and other periodic financial obligations. By leveraging blockchain technology, it provides a transparent, secure, and automated solution for managing scheduled transactions without the need for manual intervention each payment cycle.

The contract allows users to:
- Create recurring payment schedules with customizable intervals
- Execute payments automatically when they become due
- Cancel active payment schedules at any time
- Track payment history and statistics

## Project Vision
Our vision is to revolutionize recurring payment systems by providing a decentralized, trustless, and automated solution that eliminates the friction associated with traditional payment methods. We aim to:

1. **Eliminate Payment Failures**: Remove the common issues of missed payments, insufficient funds at payment time, and manual processing errors.

2. **Increase Transparency**: Provide complete visibility into payment schedules, execution history, and fund movements on an immutable blockchain ledger.

3. **Empower Financial Autonomy**: Give users full control over their recurring payment obligations without relying on centralized intermediaries or payment processors.

4. **Enable Global Adoption**: Create a borderless payment infrastructure that works seamlessly across geographical boundaries without the constraints of traditional banking systems.

5. **Build Trust Through Automation**: Use smart contracts to ensure payments are executed exactly as scheduled, building trust between payers and recipients.

## Key Features

### 1. **Create Recurring Payments**
- Set up automated payment schedules with customizable amounts and intervals
- Define payer, recipient, payment amount, and payment frequency
- Add descriptive labels for easy identification (e.g., "Netflix Subscription", "Monthly Salary")
- Secure authorization required from payer to create schedules

### 2. **Execute Scheduled Payments**
- Automatic execution of payments when they become due
- Timestamp validation to ensure payments are processed at the correct time
- Authorization checks to prevent unauthorized payment execution
- Automatic scheduling of next payment after successful execution

### 3. **Cancel Payment Schedules**
- Users can cancel active recurring payments at any time
- Immediate deactivation of payment schedules
- Statistical tracking of cancelled payments
- Authorization required to prevent unauthorized cancellations

### 4. **View Payment Details**
- Query individual payment schedules by payment ID
- Access complete payment information including next scheduled payment
- Check payment status (active/inactive)
- View payment history and execution timeline

### 5. **Payment Statistics Dashboard**
- Track total number of payments created on the platform
- Monitor currently active payment schedules
- View completed/cancelled payment count
- Real-time statistics for platform analytics

### 6. **Security Features**
- Built-in authorization checks using Stellar addresses
- Secure storage with extended Time-To-Live (TTL) for data persistence
- Immutable payment records on blockchain
- Transparent audit trail for all transactions

## Future Scope

### Phase 1: Enhanced Functionality
- **Payment Notification System**: Implement notifications for upcoming and completed payments
- **Grace Period**: Add configurable grace periods for missed payments
- **Payment Retry Logic**: Automatic retry mechanism for failed payment executions
- **Multi-Currency Support**: Enable payments in various tokens and assets on Stellar network

### Phase 2: Advanced Features
- **Conditional Payments**: Execute payments based on specific conditions or triggers (e.g., only if balance exceeds threshold)
- **Payment Splitting**: Allow payments to be automatically split among multiple recipients
- **Escrow Integration**: Add escrow functionality for dispute resolution
- **Payment Templates**: Pre-defined templates for common payment types (subscriptions, salaries, loans)

### Phase 3: DeFi Integration
- **Yield Generation**: Integrate with DeFi protocols to generate yield on locked payment funds
- **Payment Lending**: Allow users to get instant liquidity against future scheduled payments
- **Cross-Chain Payments**: Enable recurring payments across different blockchain networks
- **NFT-Gated Subscriptions**: Link payments to NFT ownership for exclusive subscriptions

### Phase 4: Enterprise Solutions
- **Bulk Payment Processing**: Handle thousands of recurring payments simultaneously
- **Payroll Management**: Complete payroll solution for organizations
- **Invoice Automation**: Automatic invoice generation and payment tracking
- **Compliance Reporting**: Built-in reporting tools for tax and regulatory compliance
- **API Integration**: RESTful APIs for integration with existing business systems

### Phase 5: User Experience
- **Mobile Application**: Native iOS and Android apps for easy management
- **Web Dashboard**: Comprehensive web interface for payment management
- **Analytics & Insights**: Detailed spending analytics and payment predictions
- **Payment Reminders**: Customizable reminder system for upcoming payments
- **Multi-Language Support**: Localization for global adoption

### Phase 6: Governance & Community
- **DAO Governance**: Community-driven decision making for protocol upgrades
- **Staking Mechanism**: Stake tokens to earn rewards from platform fees
- **Fee Reduction Program**: Lower fees for long-term users and high-volume payers
- **Dispute Resolution System**: Decentralized arbitration for payment disputes

---

## Technical Specifications

**Blockchain**: Stellar Network  
**Smart Contract Framework**: Soroban SDK  
**Programming Language**: Rust  
**Storage**: On-chain instance storage with 10,000 ledger TTL  
**Authorization**: Stellar Address-based authentication

## Getting Started

### Prerequisites
- Rust and Cargo installed
- Soroban CLI tools
- Stellar account with XLM for gas fees

### Installation
```bash
# Clone the repository
git clone <repository-url>

# Build the contract
soroban contract build

# Deploy to network
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/recurring_payment.wasm \
  --network testnet
```

### Usage Example
```rust
// Create a recurring monthly salary payment
let payment_id = contract.create_payment(
    payer_address,
    employee_address,
    5000_0000000, // 5000 XLM (7 decimal places)
    2592000,      // 30 days in seconds
    String::from_str(&env, "Monthly Salary")
);

// Execute payment when due
contract.execute_payment(payment_id);

// Cancel payment schedule
contract.cancel_payment(payment_id);

// View payment details
let payment = contract.view_payment(payment_id);
```

## Contributing
We welcome contributions from the community! Please read our contributing guidelines and submit pull requests for any enhancements.

## License
This project is licensed under the MIT License - see the LICENSE file for details.

## Support
For questions, issues, or feature requests, please open an issue on our GitHub repository or join our community Discord server.

---

## Contract details
CDILGYBVADAL5NXAOBBOTLXHGKMFDN5SB25L7RAHA5YGPYSHO3Y4H3EI
![alt text](image.png)