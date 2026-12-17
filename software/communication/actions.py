"""Map SNN action_id → order intents (Python mirror of order_manager.sv)."""

from __future__ import annotations


def map_action_to_order_intents(
    action_id: int,
    best_bid: int,
    best_ask: int,
    open_bid: bool,
    open_ask: bool,
    inventory: float,
    protocol_cfg: dict | None = None,
) -> list[dict]:
    """
    TODO: HOLD→[]; QUOTE_*→post/keep limits; CANCEL_*→cancel intents.
    Each intent: {op, side, price, qty} .
    """
    raise NotImplementedError("TODO: map_action_to_order_intents")


def apply_skew_offsets(action_id: int, inventory: float) -> tuple[int, int]:
    """
    TODO: SKEW_LONG/SHORT later — return (bid_offset_ticks, ask_offset_ticks).
    V1: return (0, 0).
    """
    raise NotImplementedError("TODO: apply_skew_offsets (reserved)")
