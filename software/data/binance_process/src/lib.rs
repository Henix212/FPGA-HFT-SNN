//! Raw Binance session → processed tick rows (LOB TOB + OBI/OFI/spread/Δmid).

pub mod features;
pub mod io;
pub mod replay;

pub use features::{compute_features, FeatureRow, TobState};
pub use io::{process_session, ProcessConfig, ProcessSummary};
pub use replay::ProcessedTick;
