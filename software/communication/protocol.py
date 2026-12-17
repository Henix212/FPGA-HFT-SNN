"""24-byte lab protocol helpers (config/protocol.yaml)."""

from __future__ import annotations


def resolve_quote_price(
    side: str,
    best_bid: int,
    best_ask: int,
    improve_ticks: int = 0,
) -> int:
    """
    TODO: join best or improve by N ticks inside the spread.
    side: "BID" | "ASK" → price_ticks int.
    """
    raise NotImplementedError("TODO: resolve_quote_price")


def encode_order_packet(
    action: int,
    side: int,
    price: int,
    qty: int,
    order_id: int,
    protocol_cfg: dict | None = None,
) -> bytes:
    """TODO: pack little-endian 24 B OR packet + XOR checksum."""
    raise NotImplementedError("TODO: encode_order_packet")


def decode_exec_report(packet: bytes) -> dict:
    """TODO: parse EXEC_REPORT → {fill|ack|reject, order_id, qty, price, ...}."""
    raise NotImplementedError("TODO: decode_exec_report")


def decode_market_data(packet: bytes) -> dict:
    """TODO: parse MD ADD/MODIFY/CANCEL/TRADE 24 B frame."""
    raise NotImplementedError("TODO: decode_market_data")


def xor_checksum(payload: bytes) -> int:
    """TODO: XOR bytes[0..22] → byte[23] (protocol.yaml checksum)."""
    raise NotImplementedError("TODO: xor_checksum")
