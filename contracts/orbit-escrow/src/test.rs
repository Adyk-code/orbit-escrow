#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::{Address as _, Ledger as _}, token, Address, BytesN, Env, String};

struct Fixture {
    env: Env,
    client: OrbitEscrowClient<'static>,
    token: Address,
    sponsor: Address,
    verifier: Address,
    agent: Address,
}

fn setup() -> Fixture {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|li| li.timestamp = 1_000);
    let contract_id = env.register(OrbitEscrow, ());
    let client = OrbitEscrowClient::new(&env, &contract_id);
    let token_admin = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(token_admin);
    let token = sac.address();
    let sponsor = Address::generate(&env);
    let verifier = Address::generate(&env);
    let agent = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token).mint(&sponsor, &1_000);
    Fixture { env, client, token, sponsor, verifier, agent }
}

fn balance(f: &Fixture, who: &Address) -> i128 {
    token::Client::new(&f.env, &f.token).balance(who)
}

#[test]
fn full_flow_create_submit_approve_pays_agent_once() {
    let f = setup();
    let id = f.client.create_bounty(&f.sponsor, &f.verifier, &f.token, &400, &2_000);
    assert_eq!(id, 1);
    assert_eq!(balance(&f, &f.sponsor), 600);

    f.client.submit_proof(
        &f.agent,
        &id,
        &BytesN::from_array(&f.env, &[7u8; 32]),
        &String::from_str(&f.env, "ipfs://proof"),
    );
    assert_eq!(f.client.get_bounty(&id).status, Status::Submitted);

    f.client.approve_and_pay(&id);
    assert_eq!(balance(&f, &f.agent), 400);
    assert_eq!(f.client.get_bounty(&id).status, Status::Paid);

    // Double-pay and refund-after-pay are both rejected.
    assert!(f.client.try_approve_and_pay(&id).is_err());
    f.env.ledger().with_mut(|li| li.timestamp = 3_000);
    assert!(f.client.try_refund_expired(&id).is_err());
    assert_eq!(balance(&f, &f.agent), 400);
}

#[test]
fn refund_after_deadline_returns_funds_to_sponsor() {
    let f = setup();
    let id = f.client.create_bounty(&f.sponsor, &f.verifier, &f.token, &250, &2_000);
    // Too early.
    assert!(f.client.try_refund_expired(&id).is_err());
    f.env.ledger().with_mut(|li| li.timestamp = 2_000);
    // Submission at/after deadline is rejected.
    assert!(f
        .client
        .try_submit_proof(
            &f.agent,
            &id,
            &BytesN::from_array(&f.env, &[1u8; 32]),
            &String::from_str(&f.env, "late"),
        )
        .is_err());
    f.client.refund_expired(&id);
    assert_eq!(balance(&f, &f.sponsor), 1_000);
    assert_eq!(f.client.get_bounty(&id).status, Status::Refunded);
}

#[test]
fn invalid_inputs_and_missing_bounty_are_rejected() {
    let f = setup();
    assert!(f.client.try_create_bounty(&f.sponsor, &f.verifier, &f.token, &0, &2_000).is_err());
    assert!(f.client.try_create_bounty(&f.sponsor, &f.verifier, &f.token, &10, &500).is_err());
    assert!(f.client.try_get_bounty(&99).is_err());
    assert_eq!(f.client.bounty_count(), 0);
}

#[test]
fn second_submission_and_approve_without_proof_are_rejected() {
    let f = setup();
    let id = f.client.create_bounty(&f.sponsor, &f.verifier, &f.token, &100, &2_000);
    assert!(f.client.try_approve_and_pay(&id).is_err());
    f.client.submit_proof(
        &f.agent,
        &id,
        &BytesN::from_array(&f.env, &[3u8; 32]),
        &String::from_str(&f.env, "ipfs://a"),
    );
    let other = Address::generate(&f.env);
    assert!(f
        .client
        .try_submit_proof(
            &other,
            &id,
            &BytesN::from_array(&f.env, &[4u8; 32]),
            &String::from_str(&f.env, "ipfs://b"),
        )
        .is_err());
}
