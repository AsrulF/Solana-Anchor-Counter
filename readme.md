# Solana Anchor Counter (Advanced)

A complete "Hello World"-style counter on Solana built with **Anchor Framework** — but with real-world features.

### Features
- Single global PDA counter using seed `"my-counter"`
- Authority-protected (only the initializer can modify)
- Instructions:
  - `initialize` – create counter with initial value
  - `update` – set value directly
  - `increment` – add any amount (overflow-protected)
  - `decrement` – subtract any amount (underflow-protected)
  - `close` – close the account and return all rent SOL to authority
- Emits `DataChangedEvent` on every change
- Emits `ClosedAccount` event when destroyed
- Full manual testing with `anchor-client` on localnet

### How to Run

```bash
# Terminal 1 – Start validator
solana-test-validator --reset --quiet

# Terminal 2 – Deploy & test
anchor build
anchor deploy
cargo test test_counter_full_flow -- --nocapture