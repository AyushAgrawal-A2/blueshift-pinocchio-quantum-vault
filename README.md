# blueshift-pinocchio-quantum-vault

Lamport vault for the Blueshift challenge, spendable with a Winternitz one-time signature — a
hash-based scheme with no elliptic-curve assumption, hence the "quantum" in the name. `open` creates
a vault at a PDA that commits to the hash of a Winternitz public key; a spend supplies a signature
from which the program recovers the public key, re-derives the PDA, and compares.

`no_std` Pinocchio program. Dependencies: `pinocchio` 0.11.2, `pinocchio-system` 0.6.1,
`solana-winternitz` 0.1.1, `solana-nostd-sha256` 0.2.0. Program ID is the fixed Blueshift test
address `22222222222222222222222222222222222222222222`.

The vault PDA uses seeds `[pubkey_hash (32 bytes), bump]` and is a zero-data account owned by the
program. `pubkey_hash` is `WinternitzPubkey::merklize()`: solana-winternitz 0.1.1 uses keccak hash
chains truncated to 28 bytes, 32 chains (hence 896-byte signatures), and a keccak merkle root as the
32-byte commitment.

## Instructions

| disc | name | accounts | data |
|------|------|----------|------|
| 0 | open | payer, vault, system program | hash [32] · bump |
| 1 | split | vault, split, refund | signature [896] · amount u64 LE · bump |
| 2 | close | vault, refund | signature [896] · bump |

Signed messages:

| instruction | message |
|-------------|---------|
| split | amount LE (8) ‖ split address (32) ‖ refund address (32) — 72 bytes |
| close | refund address (32) |

Verification is recovery-based. `recover_pubkey(message)` hashes each 28-byte signature chunk
`digest[i]` more times, where `digest = keccak(message)`; only a signature produced by the committed
key over exactly this message recovers a public key whose merkle root matches the PDA seed. The PDA
is then recomputed as `sha256(hash ‖ bump ‖ program_id ‖ "ProgramDerivedAddress")` and compared
against the vault address, which is additionally required to be off-curve — the same pair of
checks `create_program_address` performs.

`split` credits `amount` to `split` and the remainder to `refund`; `close` sends everything to
`refund`; both close the vault. Neither requires a transaction signer — authorization is entirely
the one-time signature, and the payout addresses are bound inside the signed message, so the
transaction can be submitted by anyone without being able to redirect funds. Closing the vault on
every successful spend is what enforces "one-time" at the program level.

## Build

```bash
cargo build-sbf
```

No test suite in this repo; the program is exercised by the Blueshift challenge tests.
