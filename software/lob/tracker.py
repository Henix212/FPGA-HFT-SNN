"""Software LOB / top-of-book state (mirror lob_tracker.sv)."""

from __future__ import annotations

from dataclasses import dataclass, field


@dataclass
class LobState:
    best_bid: int = 0
    best_ask: int = 0
    bid_qty: int = 0
    ask_qty: int = 0
    mid: int = 0
    spread: int = 0
    inventory: float = 0.0
    has_open_bid: bool = False
    has_open_ask: bool = False
    open_bid_px: int | None = None
    open_ask_px: int | None = None
    open_bid_qty: int = 0
    open_ask_qty: int = 0
    extras: dict = field(default_factory=dict)


def apply_tick(state: LobState, tick: dict) -> LobState:
    """TODO: update TOB from DEPTH/TRADE/SNAPSHOT tick; return state."""
    raise NotImplementedError("TODO: apply_tick")


def apply_fill(state: LobState, fill: dict) -> LobState:
    """TODO: update inventory + clear/reduce open order on fill."""
    raise NotImplementedError("TODO: apply_fill")


def apply_quote_intent(state: LobState, intent: dict) -> LobState:
    """TODO: set/clear has_open_* and prices from post/cancel intent."""
    raise NotImplementedError("TODO: apply_quote_intent")
