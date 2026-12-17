"""Offline MM policy replay on ticks (queue-aware fills)."""

from __future__ import annotations

from typing import Callable

import numpy as np


def run_mm_backtest(
    ticks: list[dict],
    policy_fn: Callable[[np.ndarray, dict], int],
    cfg: dict,
    risk_cfg: dict,
) -> tuple[list[dict], dict]:
    """
    TODO: encode spikes (+ state), call policy_fn → action, simulate fills/PnL.
    Returns (ledger, metrics).
    """
    raise NotImplementedError("TODO: run_mm_backtest")


def baseline_quote_always(spike: np.ndarray, state: dict) -> int:
    """TODO: always QUOTE_BOTH (action 3) if risk allows else HOLD."""
    raise NotImplementedError("TODO: baseline_quote_always")


def baseline_hold_always(spike: np.ndarray, state: dict) -> int:
    """TODO: always HOLD (0)."""
    raise NotImplementedError("TODO: baseline_hold_always")
