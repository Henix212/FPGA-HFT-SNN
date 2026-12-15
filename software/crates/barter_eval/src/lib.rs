//! Policy evaluation adapters for [barter-rs](https://github.com/barter-rs/barter-rs).
//!
//! Track A (PnL backtest / paper) — see `docs/BARTER_EVAL.md` and `plan.md` §6.0.
//! Not the Basys3 UART lab path (`matching_engine` / `exchange_simulator`).

/// Placeholder until phase 2b wires `AlgoStrategy` + `RiskManager`.
pub fn crate_ready() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke() {
        assert!(crate_ready());
    }
}
