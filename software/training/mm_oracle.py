"""MM Stage-A oracle labels — implement these next (see config/snn.yaml training.reward)."""

from __future__ import annotations

from typing import Any

import numpy as np


def simulate_maker_fill(
    side: str,
    price: int,
    queue_pos: int,
    trades_ahead: list[dict],
) -> dict | None:
    """
    TODO: decide if a resting maker order at `price` fills given trades_ahead.
    side: "BID" | "ASK"
    returns fill_event dict {qty, price, ts, ...} or None
    """
    raise NotImplementedError("TODO: simulate_maker_fill")


def score_mm_action(
    action_id: int,
    path_window: list[dict],
    lob_state: dict,
    reward_cfg: dict,
) -> float:
    """
    TODO: scalar reward for one action over horizon_ticks.
    maker_spread − adverse_selection − λ q^2 − message_penalty
    (weights in reward_cfg)
    """
    raise NotImplementedError("TODO: score_mm_action")


def build_mm_oracle_labels(
    ticks: list[dict],
    reward_cfg: dict,
    risk_cfg: dict | None = None,
) -> np.ndarray:
    """
    TODO: walk ticks, maintain inventory + open bid/ask, for each t score
    actions 0..6 and take argmax → action_ids shape (T,), dtype int64.
    Do NOT label mid-direction BUY/SELL.
    """
    raise NotImplementedError("TODO: build_mm_oracle_labels")


def compute_mm_class_weights(label_counts: np.ndarray | list[int]) -> list[float]:
    """
    TODO: inverse-frequency (or effective-number) weights for 7 MM classes.
    CANCEL_* often rarer than QUOTE_*.
    """
    raise NotImplementedError("TODO: compute_mm_class_weights")


def apply_oracle_step(
    action_id: int,
    tick: dict,
    state: dict,
    risk_cfg: dict,
) -> dict:
    """
    TODO: mutate oracle sim state after choosing action (post/cancel/fill update).
    Returns updated state.
    """
    raise NotImplementedError("TODO: apply_oracle_step")


def export_oracle_npz(
    spikes: np.ndarray,
    labels: np.ndarray,
    out_path: str,
    meta: dict[str, Any] | None = None,
) -> None:
    """TODO: np.savez_compressed(out_path, spikes=..., labels=..., **meta)."""
    raise NotImplementedError("TODO: export_oracle_npz")
