#![no_std]
//! OrbitEscrow — bounty escrow for autonomous agents on Stellar.
//!
//! A sponsor locks tokens in this contract for a piece of work. Any agent can
//! submit proof (a hash plus a URI pointing at the deliverable). A designated
//! verifier approves, which releases the escrow to the agent. If the deadline
//! passes with no approved submission, the sponsor can refund. Funds move
//! exactly once: paid or refunded, never both.

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, token, Address, BytesN,
    Env, String,
};

#[derive(Clone, PartialEq, Debug)]
#[contracttype]
pub enum Status {
    Open,
    Submitted,
    Paid,
    Refunded,
}

#[derive(Clone)]
#[contracttype]
pub struct Bounty {
    pub sponsor: Address,
    pub verifier: Address,
    pub token: Address,
    pub amount: i128,
    pub deadline: u64,
    pub status: Status,
    pub agent: Option<Address>,
    pub proof_hash: Option<BytesN<32>>,
    pub proof_uri: Option<String>,
}

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    BountyNotFound = 1,
    InvalidAmount = 2,
    InvalidDeadline = 3,
    DeadlinePassed = 4,
    DeadlineNotReached = 5,
    NotOpen = 6,
    NoSubmission = 7,
    AlreadyFinalized = 8,
}

#[contracttype]
enum DataKey {
    Counter,
    Bounty(u64),
}

const TTL_THRESHOLD: u32 = 100_000;
const TTL_EXTEND: u32 = 200_000;

#[contract]
pub struct OrbitEscrow;

#[contractimpl]
impl OrbitEscrow {
    /// Create and fund a bounty. Pulls `amount` of `token` from the sponsor
    /// into escrow. Returns the new bounty id.
    pub fn create_bounty(
        env: Env,
        sponsor: Address,
        verifier: Address,
        token: Address,
        amount: i128,
        deadline: u64,
    ) -> Result<u64, Error> {
        sponsor.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        if deadline <= env.ledger().timestamp() {
            return Err(Error::InvalidDeadline);
        }
        token::Client::new(&env, &token).transfer(
            &sponsor,
            &env.current_contract_address(),
            &amount,
        );
        let id: u64 = env.storage().instance().get(&DataKey::Counter).unwrap_or(0) + 1;
        env.storage().instance().set(&DataKey::Counter, &id);
        let bounty = Bounty {
            sponsor,
            verifier,
            token,
            amount,
            deadline,
            status: Status::Open,
            agent: None,
            proof_hash: None,
            proof_uri: None,
        };
        Self::save(&env, id, &bounty);
        env.events().publish((symbol_short!("created"), id), amount);
        Ok(id)
    }

    /// Submit proof of work. First valid submission before the deadline wins
    /// the slot; the verifier then decides on payment.
    pub fn submit_proof(
        env: Env,
        agent: Address,
        bounty_id: u64,
        proof_hash: BytesN<32>,
        proof_uri: String,
    ) -> Result<(), Error> {
        agent.require_auth();
        let mut bounty = Self::load(&env, bounty_id)?;
        if bounty.status != Status::Open {
            return Err(Error::NotOpen);
        }
        if env.ledger().timestamp() >= bounty.deadline {
            return Err(Error::DeadlinePassed);
        }
        bounty.agent = Some(agent);
        bounty.proof_hash = Some(proof_hash);
        bounty.proof_uri = Some(proof_uri);
        bounty.status = Status::Submitted;
        Self::save(&env, bounty_id, &bounty);
        env.events().publish((symbol_short!("proof"), bounty_id), bounty.amount);
        Ok(())
    }

    /// Verifier approves the submitted proof and releases escrow to the agent.
    pub fn approve_and_pay(env: Env, bounty_id: u64) -> Result<(), Error> {
        let mut bounty = Self::load(&env, bounty_id)?;
        bounty.verifier.require_auth();
        if bounty.status == Status::Paid || bounty.status == Status::Refunded {
            return Err(Error::AlreadyFinalized);
        }
        let agent = match &bounty.agent {
            Some(agent) if bounty.status == Status::Submitted => agent.clone(),
            _ => return Err(Error::NoSubmission),
        };
        bounty.status = Status::Paid;
        Self::save(&env, bounty_id, &bounty);
        token::Client::new(&env, &bounty.token).transfer(
            &env.current_contract_address(),
            &agent,
            &bounty.amount,
        );
        env.events().publish((symbol_short!("paid"), bounty_id), bounty.amount);
        Ok(())
    }

    /// After the deadline, an unpaid bounty can be refunded to the sponsor.
    /// Callable by anyone; funds can only go back to the sponsor.
    pub fn refund_expired(env: Env, bounty_id: u64) -> Result<(), Error> {
        let mut bounty = Self::load(&env, bounty_id)?;
        if bounty.status == Status::Paid || bounty.status == Status::Refunded {
            return Err(Error::AlreadyFinalized);
        }
        if env.ledger().timestamp() < bounty.deadline {
            return Err(Error::DeadlineNotReached);
        }
        bounty.status = Status::Refunded;
        Self::save(&env, bounty_id, &bounty);
        token::Client::new(&env, &bounty.token).transfer(
            &env.current_contract_address(),
            &bounty.sponsor,
            &bounty.amount,
        );
        env.events().publish((symbol_short!("refunded"), bounty_id), bounty.amount);
        Ok(())
    }

    pub fn get_bounty(env: Env, bounty_id: u64) -> Result<Bounty, Error> {
        Self::load(&env, bounty_id)
    }

    pub fn bounty_count(env: Env) -> u64 {
        env.storage().instance().get(&DataKey::Counter).unwrap_or(0)
    }

    fn load(env: &Env, bounty_id: u64) -> Result<Bounty, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Bounty(bounty_id))
            .ok_or(Error::BountyNotFound)
    }

    fn save(env: &Env, bounty_id: u64, bounty: &Bounty) {
        let key = DataKey::Bounty(bounty_id);
        env.storage().persistent().set(&key, bounty);
        env.storage().persistent().extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND);
    }
}

mod test;
