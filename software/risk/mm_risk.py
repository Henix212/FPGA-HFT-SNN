"""Software mirror of risk_controller.sv / risk.yaml."""

from __future__ import annotations


def inventory_allows_quote(
    side: str,
    inventory: float,
    max_inventory: float,
    block_fraction: float,
) -> bool:
    """
    TODO: block adding to overloaded side when |q| >= block_fraction * Qmax.
    side: "BID" | "ASK"
    """
    raise NotImplementedError("TODO: inventory_allows_quote")


def force_cancel_on_kill(open_bid: bool, open_ask: bool) -> int:
    """TODO: if any open → CANCEL_ALL else HOLD. Returns action_id."""
    raise NotImplementedError("TODO: force_cancel_on_kill")


def risk_approve_mm_action(
    action_code: int,
    inventory: float,
    open_bid: bool,
    open_ask: bool,
    rate_state: dict,
    risk_cfg: dict,
) -> tuple[int, int]:
    """
    TODO: gate QUOTE_*/CANCEL_* vs inventory / open caps / rate limiter.
    Returns (approved_action_id, reject_flags).
    Cancels bypass rate limit if risk_cfg says so.
    """
    raise NotImplementedError("TODO: risk_approve_mm_action")
