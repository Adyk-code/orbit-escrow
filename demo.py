#!/usr/bin/env python3
"""OrbitEscrow demo: verify the live testnet deployment in one command.

No dependencies beyond the Python 3 standard library. Reads Horizon testnet
and confirms every step of the escrow lifecycle actually settled on-chain:
deploy -> create+fund -> submit proof -> approve+pay, plus a second bounty
that expired and was refunded.
"""
import json
import urllib.request

HORIZON = "https://horizon-testnet.stellar.org"
CONTRACT = "CC6E3XD7NL3C3PE75HTKUYOHGFQXG4TBW3AAP6C2I544ZXBDKFV3RBCX"
AGENT = "GD3RSTDDTGQPPL5F6KMC6U6LOVTWVRGNVLHGZKS6SCDZ7UWYX5WCAKQZ"

STEPS = [
    ("Upload WASM", "09bd6ff43f20a4356d5da7458c11ff175502f42fa0291c7a79d7b39f333d691e"),
    ("Deploy contract", "ab2c5bba4a0a99f06fbf5e65f0a4d4228fba464d2e6637646647708789ea22dd"),
    ("Bounty #1 create+fund 100 XLM", "f02f3c882f14bc3cb2e344333ab042e32ba4a8b8d3204aed7288dca309a35d6a"),
    ("Bounty #1 agent submits proof", "1873d9758662bc08bf97c15a5e8a0989b75682005ae7d108bf1e37af93e2d3ca"),
    ("Bounty #1 verifier approves, agent paid", "690ed44e4362ed3c54a73f53fcb9bfbadaeb675120bbfdd6b77e3d73f45367e2"),
    ("Bounty #2 create+fund 10 XLM", "f57d9abfd6e682a621159759efd9a59bc7a698d4f6b44cc1d8ae105c89ecbace"),
    ("Bounty #2 expired, refunded to sponsor", "c09e5f5b30bd3140de249694a4fef7a554987670cf699bacab0d23eb1c965ac2"),
]


def get(path):
    with urllib.request.urlopen(HORIZON + path, timeout=30) as r:
        return json.load(r)


def main():
    print(f"OrbitEscrow on Stellar testnet\nContract: {CONTRACT}\n")
    ok = True
    for label, tx in STEPS:
        data = get(f"/transactions/{tx}")
        status = "OK " if data.get("successful") else "FAIL"
        ok = ok and bool(data.get("successful"))
        print(f"[{status}] {label}\n       https://stellar.expert/explorer/testnet/tx/{tx}")
    acct = get(f"/accounts/{AGENT}")
    native = [b for b in acct["balances"] if b["asset_type"] == "native"][0]
    print(f"\nAgent {AGENT}\nNative balance: {native['balance']} XLM "
          f"(friendbot 10,000 + 100 bounty payout - fees)")
    print("\nAll steps settled on-chain." if ok else "\nSome steps FAILED.")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
