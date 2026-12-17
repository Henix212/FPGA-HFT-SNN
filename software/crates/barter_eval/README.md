# barter_eval

Thin workspace crate for **[barter-rs](https://github.com/barter-rs/barter-rs)** policy evaluation.

- Map SNN (or baseline) actions → order intents (`AlgoStrategy`)
- `RiskManager` aligned with `config/risk.yaml`
- Historical feeds from project ticks / replay
- Reports → `results/backtests/`

Spec: `docs/BARTER_EVAL.md`, `plan.md` §6.0 / phase 2b.
