"""Replay processed ticks to callbacks / UART later."""

from __future__ import annotations

from collections.abc import Callable, Iterator
from pathlib import Path


def iter_ticks_jsonl(path: str | Path) -> Iterator[dict]:
    """TODO: yield parsed JSON lines from session_*_ticks.jsonl."""
    raise NotImplementedError("TODO: iter_ticks_jsonl")


def replay_session(
    path: str | Path,
    on_tick: Callable[[dict], None],
    max_ticks: int | None = None,
) -> int:
    """TODO: stream ticks into on_tick; return count processed."""
    raise NotImplementedError("TODO: replay_session")


def ticks_to_md_packets(ticks: list[dict], protocol_cfg: dict) -> list[bytes]:
    """TODO: convert ticks → 24 B MD frames for FPGA HIL."""
    raise NotImplementedError("TODO: ticks_to_md_packets")
