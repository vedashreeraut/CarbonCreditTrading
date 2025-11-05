# Proof of Existence

## Project Title
**Proof of Existence - Blockchain Timestamping Service**

## Project Description
Proof of Existence is a decentralized timestamping service built on the Stellar blockchain using Soroban smart contracts. It enables users to prove that a document existed at a specific point in time without revealing the document's contents. By storing cryptographic hashes of documents on the blockchain with immutable timestamps, users can establish verifiable proof of ownership, creation, or existence for any digital file.

This service is particularly valuable for intellectual property protection, legal documentation, content creation verification, and any scenario where proving the existence of a document at a specific time is crucial.

### Project Vision
Our vision is to democratize access to notarization and timestamping services by leveraging blockchain technology. We aim to:

- **Eliminate intermediaries**: Remove the need for expensive notary services and centralized timestamp authorities
- **Ensure immutability**: Provide tamper-proof evidence of document existence through blockchain's inherent properties
- **Maintain privacy**: Allow users to prove document existence without revealing sensitive content
- **Enable global accessibility**: Offer a borderless service available to anyone with internet access
- **Build trust**: Create a transparent and verifiable system for establishing proof of existence

By building on Stellar's fast and low-cost blockchain infrastructure, we make cryptographic timestamping accessible and practical for everyday use, from protecting creative works to securing legal documents.

### Key Features

#### 1. **Document Registration**
- Register any document by submitting its SHA-256 hash to the blockchain
- Automatic timestamping using Stellar ledger time ensures accuracy and immutability
- Owner identification and optional description for context
- Duplicate prevention - each document can only be registered once

#### 2. **Proof Verification**
- Instantly verify if a document was registered on the blockchain
- Retrieve the exact timestamp when the document was first registered
- Public verification - anyone can check proof of existence with the document hash

#### 3. **Ownership Tracking**
- Associate document proofs with owner identifiers
- Add optional descriptions for better record-keeping
- Maintain a complete audit trail of registered documents

#### 4. **Decentralized Storage**
- All proofs stored on Stellar blockchain ensuring permanence
- No central point of failure
- Transparent and publicly verifiable records
- Extended storage TTL for long-term persistence

#### 5. **Privacy Preservation**
- Only cryptographic hashes are stored, never the actual documents
- Content remains completely private
- Verification possible without exposing document contents

### Future Scope

#### Phase 1: Enhanced Functionality
- **Multi-signature support**: Allow multiple parties to co-sign document proofs
- **Proof revocation**: Enable owners to mark proofs as revoked or superseded
- **Batch registration**: Support registering multiple documents in a single transaction
- **Metadata enrichment**: Add support for IPFS links, document types, and custom tags

#### Phase 2: Integration & Tooling
- **Web interface**: User-friendly dApp for easy document registration and verification
- **CLI tool**: Command-line interface for developer and power user workflows
- **API service**: RESTful API for third-party integrations
- **Browser extensions**: Quick verification tools for Chrome, Firefox, and Edge
- **Mobile applications**: iOS and Android apps for on-the-go verification

#### Phase 3: Advanced Features
- **Document versioning**: Track multiple versions of the same document with timestamp chains
- **Hierarchical proofs**: Support for document collections and folder structures
- **Smart contract notifications**: Event emission for real-time monitoring
- **Cross-chain bridges**: Expand to other blockchain networks for broader reach
- **NFT integration**: Convert proofs into tradeable NFTs for ownership transfer

#### Phase 4: Enterprise Solutions
- **Organizational accounts**: Multi-user accounts with role-based access control
- **Compliance reporting**: Automated audit logs and compliance documentation
- **SLA guarantees**: Enterprise-grade service level agreements
- **Private deployments**: Option for organizations to deploy private instances
- **Legal framework integration**: Partnerships with legal tech platforms for seamless workflow

#### Phase 5: Ecosystem Development
- **Developer SDK**: Comprehensive libraries for JavaScript, Python, Rust, and Go
- **Marketplace**: Platform for third-party applications and services
- **Education programs**: Documentation, tutorials, and certification courses
- **Community governance**: Transition to DAO for decentralized decision-making
- **Incentive mechanisms**: Reward system for validators and early adopters

---

## Technical Specifications

### Smart Contract Functions

1. **`register_proof(doc_hash, owner, description)`**
   - Registers a new document proof on the blockchain
   - Returns: `bool` (true if successful, false if already exists)

2. **`get_proof(doc_hash)`**
   - Retrieves complete proof information for a document
   - Returns: `DocumentProof` struct

3. **`verify_existence(doc_hash)`**
   - Quick verification of document existence
   - Returns: `u64` timestamp (0 if not found)

4. **`get_total_proofs()`**
   - Returns total count of registered proofs
   - Returns: `u64`

### Data Structure

```rust
DocumentProof {
    doc_hash: BytesN<32>,    // SHA-256 hash
    timestamp: u64,          // Ledger timestamp
    owner: String,           // Owner identifier
    description: String,     // Optional description
    exists: bool            // Existence flag
}
```

---

## Getting Started

### Prerequisites
- Rust and Cargo installed
- Soroban CLI tools
- Stellar account with testnet/mainnet access

### Installation
```bash
# Clone the repository
git clone <repository-url>

# Build the contract
cargo build --target wasm32-unknown-unknown --release

# Deploy to Stellar testnet
soroban contract deploy --wasm target/wasm32-unknown-unknown/release/proof_of_existence.wasm
```

### Usage Example
```bash
# Generate document hash
sha256sum document.pdf

# Register proof (replace with actual hash and contract ID)
soroban contract invoke \
  --id <CONTRACT_ID> \
  --fn register_proof \
  --arg <DOC_HASH> \
  --arg "Owner Name" \
  --arg "Important Contract"

# Verify existence
soroban contract invoke \
  --id <CONTRACT_ID> \
  --fn verify_existence \
  --arg <DOC_HASH>
```

---

## Contributing
We welcome contributions! Please read our contributing guidelines and submit pull requests to help improve the project.

## License
This project is licensed under the MIT License - see the LICENSE file for details.

## Contact
For questions, support, or collaboration opportunities, please reach out through our community channels or open an issue on GitHub.

## Contract Details
Contract ID: CCMRSZPBJPQSPJ5ZMA4A4HOJUKZKLTWC7Y43QJWPYAKH6D2NYJ3MNXEX
![alt text](image.png)