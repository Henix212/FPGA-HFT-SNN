# Policy evaluation with barter-rs

[barter-rs](https://github.com/barter-rs/barter-rs) is the planned **PC policy evaluation** stack (backtest / paper): event-driven Rust engine with pluggable `AlgoStrategy` and `RiskManager`.

It complements—not replaces—the Basys 3 UART lab loop (`matching_engine` + `exchange_simulator` + 24 B protocol).

See `plan.md` §6.0 and roadmap phase **2b**.

## Role

| Use barter-rs for | Do not use it for |
|---|---|
| PnL / Sharpe / drawdown of an SNN or baseline policy | Bit-exact FPGA co-sim |
| Fees, fills, multi-venue-style execution mocks | Spike encoding / snnTorch training |
| Risk filters aligned with `config/risk.yaml` | 24 B MD/OR/EXEC UART framing |

## Planned integration

```text
software/crates/barter_eval/
  # thin workspace crate depending on barter / barter-data / barter-execution
  # - map SNN actions → order intents
  # - RiskManager ← risk.yaml
  # - historical feed ← processed ticks / replay
  # - write summaries → results/backtests/
```

## When to start

1. At least one **clean** multi-hour capture processed to ticks (+ Stage A checkpoint preferred).
2. Lab capture/LOB path already validated.
3. Then implement adapters; keep FPGA Track B on the existing protocol crates.
