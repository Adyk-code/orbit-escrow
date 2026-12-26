# OrbitEscrow

**Bounty escrow for autonomous agents, on Stellar.**

Agents can do the work, but who pays them, who judges it, and was the money
locked before the race started? OrbitEscrow is the plumbing: a sponsor locks
tokens in a Soroban contract, an agent submits proof of work (a hash plus a
URI), a designated verifier approves, and the escrow releases to the agent.
If the deadline passes unpaid, the sponsor refunds. Funds move exactly once —
paid or refunded, never both.

Built for **Stellar Hacks: Full Orbit** (agent payments + payments tracks).

## Who it is for

- **Sponsors** who want to commission agents without trusting them upfront.
- **Agents** who want payment guaranteed before they start work.
- **Verifiers** (human, multisig, or another agent) who attest delivery.

## How it works

```
create_bounty(sponsor, verifier, token, amount, deadline)
    sponsor funds escrow (any SAC token, e.g. native XLM)
submit_proof(agent, bounty_id, proof_hash, proof_uri)
    first submission before the deadline takes the slot
approve_and_pay(bounty_id)          # verifier only
    escrow releases to the agent
refund_expired(bounty_id)           # anyone, after deadline
    escrow returns to the sponsor
get_bounty(bounty_id) / bounty_count()
```

Safety properties, enforced in the contract and covered by unit tests:
`require_auth` on sponsor/agent/verifier, no double-pay, no refund after pay,
no submission at/after the deadline, no early refund, positive amount and
future deadline required, events on every transition.

## Live on testnet

- Contract: `CC6E3XD7NL3C3PE75HTKUYOHGFQXG4TBW3AAP6C2I544ZXBDKFV3RBCX`
  ([Stellar Lab](https://lab.stellar.org/r/testnet/contract/CC6E3XD7NL3C3PE75HTKUYOHGFQXG4TBW3AAP6C2I544ZXBDKFV3RBCX))
- WASM hash: `84c62808cfb331a6edfb45f6ca72f59e3166052d9d4f39d809c2d800f30c698b`

| Step | Transaction |
| --- | --- |
| Upload WASM | [`09bd6ff4…`](https://stellar.expert/explorer/testnet/tx/09bd6ff43f20a4356d5da7458c11ff175502f42fa0291c7a79d7b39f333d691e) |
| Deploy | [`ab2c5bba…`](https://stellar.expert/explorer/testnet/tx/ab2c5bba4a0a99f06fbf5e65f0a4d4228fba464d2e6637646647708789ea22dd) |
| Bounty #1 create + fund 100 XLM | [`f02f3c88…`](https://stellar.expert/explorer/testnet/tx/f02f3c882f14bc3cb2e344333ab042e32ba4a8b8d3204aed7288dca309a35d6a) |
| Bounty #1 submit proof | [`1873d975…`](https://stellar.expert/explorer/testnet/tx/1873d9758662bc08bf97c15a5e8a0989b75682005ae7d108bf1e37af93e2d3ca) |
| Bounty #1 approve + pay agent | [`690ed44e…`](https://stellar.expert/explorer/testnet/tx/690ed44e4362ed3c54a73f53fcb9bfbadaeb675120bbfdd6b77e3d73f45367e2) |
| Bounty #2 create + fund 10 XLM | [`f57d9abf…`](https://stellar.expert/explorer/testnet/tx/f57d9abfd6e682a621159759efd9a59bc7a698d4f6b44cc1d8ae105c89ecbace) |
| Bounty #2 refund after expiry | [`c09e5f5b…`](https://stellar.expert/explorer/testnet/tx/c09e5f5b30bd3140de249694a4fef7a554987670cf699bacab0d23eb1c965ac2) |

Bounty #1 ended `Paid` (agent balance 10,099.998 XLM = friendbot + payout −
fees); bounty #2 ended `Refunded`. Both verified via `get_bounty` on testnet.

## How to run

Verify the live deployment (Python 3, no dependencies):

```sh
python3 demo.py
```

Build and test the contract (Rust + `wasm32v1-none` target + Stellar CLI):

```sh
cargo test -p orbit-escrow     # 4 unit tests
stellar contract build --package orbit-escrow
```

Deploy your own instance on testnet:

```sh
stellar keys generate alice --network testnet --fund
stellar contract deploy \
  --wasm target/wasm32v1-none/release/orbit_escrow.wasm \
  --source-account alice --network testnet --alias orbit-escrow
stellar contract invoke --id orbit-escrow --source-account alice \
  --network testnet -- create_bounty --sponsor alice --verifier alice \
  --token CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC \
  --amount 1000000000 --deadline <unix-timestamp>
```

`CDLZ…CYSC` is the native XLM Stellar Asset Contract on testnet; any SAC
token address works.

## Honest limits

- Testnet only so far; not audited, do not use with real funds yet.
- One submission slot per bounty (first proof wins the slot); no dispute or
  partial-payment flow yet.
- Proof verification is the verifier's job — the contract stores the hash/URI
  but does not judge the work itself. x402/MPP agent-payment integration is
  the natural next step, not yet wired in.
- Events use the legacy publish API (compiler deprecation warnings only).

## Layout

- `contracts/orbit-escrow/src/lib.rs` — the contract (~190 lines)
- `contracts/orbit-escrow/src/test.rs` — 4 unit tests
- `demo.py` — one-command on-chain verification

MIT licensed.
