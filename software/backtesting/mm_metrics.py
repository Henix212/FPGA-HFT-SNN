"""Maker MM evaluation metrics."""

from __future__ import annotations

from typing import Any


def compute_mm_metrics(ledger: list[dict]) -> dict[str, Any]:
    """
    TODO: from fill/quote ledger compute:
    maker_pnl, fill_rate, maker_taker_ratio, avg_|inventory|, adverse_ticks, msg_count.
    """
    raise NotImplementedError("TODO: compute_mm_metrics")


def compare_baselines(metrics_policy: dict, metrics_baselines: dict[str, dict]) -> dict:
    """TODO: table vs quote-always / hold-always / random."""
    raise NotImplementedError("TODO: compare_baselines")
