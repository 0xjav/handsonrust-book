# DAO Watch

A read-only, Dune-first service for identifying **potentially dormant** DAO governance and treasuries on Ethereum, Arbitrum One, and OP Mainnet. It does not buy governance tokens, vote, submit proposals, or execute treasury transactions.

## MVP capabilities

- Declares the three supported networks and their chain IDs.
- Fetches the latest results of a configured Dune query for each network.
- Produces an explainable dormancy assessment from governance, treasury, signer, and participation signals.
- Uses cautious labels: inactivity is evidence for human review, not proof that a DAO or its assets are abandoned.

## Run locally

Requires a recent Rust toolchain.

```bash
cp .env.example .env
# Fill in DUNE_API_KEY and the query IDs, then export the file:
set -a; . ./.env; set +a
cargo run
```

The API listens on `127.0.0.1:3000` by default.

## API

### Supported networks

```bash
curl http://127.0.0.1:3000/v1/networks
```

### Latest cached Dune result

Create and publish one Dune query per network, then place its numeric query ID in the corresponding environment variable. The service reads Dune's latest query result; it does not execute or modify queries.

```bash
curl http://127.0.0.1:3000/v1/dune/ethereum
curl http://127.0.0.1:3000/v1/dune/arbitrum
curl http://127.0.0.1:3000/v1/dune/optimism
```

### Assess dormancy signals

```bash
curl -X POST http://127.0.0.1:3000/v1/assess \
  -H 'content-type: application/json' \
  -d '{
    "days_since_proposal": 400,
    "days_since_treasury_activity": 300,
    "days_since_signer_activity": 400,
    "recent_voter_participation": 0.03,
    "governance_reachable": false
  }'
```

The scoring formula caps inactivity contributions after one year and weights proposal inactivity (30%), treasury inactivity (20%), signer inactivity (15%), low voter participation (20%), and unreachable governance (15%). Scores are classified as `active`, `needs review`, or `potentially dormant`.

## Next milestone

Build and validate three Dune queries that normalize OpenZeppelin/Compound governor events, Safe transactions, ETH/ERC-20 balances, and recent participation into the signals accepted by this service. Persist snapshots in PostgreSQL before adding scheduled refreshes and notifications.

