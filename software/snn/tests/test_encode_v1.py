import numpy as np

from snn_encode.encode import encode_one, encode_session
from snn_encode.norm import EncodingConfig, ofi_norm


def _cfg(**kwargs):
    base = dict(
        version=1,
        obi_th=0.3,
        ofi_th=0.5,
        dmid_th=0.2,
        spread_ticks_max=1_000_000,
        inv_warn=0.5,
        inv_max=0.85,
        ofi_scale=100.0,
        dmid_scale=100.0,
        inventory_enabled=False,
    )
    base.update(kwargs)
    return EncodingConfig(**base)


def _tick(**kwargs):
    t = dict(
        seq=0,
        event="SNAPSHOT",
        bid_px=100,
        bid_qty=10,
        ask_px=101,
        ask_qty=10,
        spread=1_000_000,
        mid=100,
        delta_mid=0,
        obi=0.0,
        ofi=0,
    )
    t.update(kwargs)
    return t


def test_ofi_null():
    assert ofi_norm(None, 100.0) == 0.0


def test_first_tick_no_book_events():
    cfg = _cfg()
    row, _ = encode_one(_tick(obi=0.9), None, cfg)
    assert row[0:4].tolist() == [0, 0, 0, 0]
    assert row[6] == 1
    assert row[8:10].tolist() == [0, 0]
    assert row[13:16].sum() == 0


def test_trade_buy_sell():
    cfg = _cfg()
    buy, prev = encode_one(
        _tick(event="TRADE", trade_buyer_maker=False, seq=1), None, cfg
    )
    sell, _ = encode_one(
        _tick(event="TRADE", trade_buyer_maker=True, seq=2), prev, cfg
    )
    assert buy[4] == 1 and buy[5] == 0
    assert sell[4] == 0 and sell[5] == 1
    assert buy[0:4].sum() == 0


def test_depth_bid_cancel():
    cfg = _cfg()
    t0 = _tick(event="DEPTH", bid_qty=10, seq=0)
    t1 = _tick(event="DEPTH", bid_qty=5, seq=1)
    spikes, _ = encode_session([t0, t1], cfg)
    assert spikes[1, 1] == 1
    assert spikes[1, 0] == 0


def test_inv_always_zero():
    cfg = _cfg()
    spikes, _ = encode_session(
        [
            _tick(seq=0),
            _tick(event="TRADE", trade_buyer_maker=False, seq=1, ofi=None),
        ],
        cfg,
    )
    assert spikes[:, 13:16].sum() == 0


def test_ofi_null_on_snapshot_channels():
    cfg = _cfg()
    row, _ = encode_one(_tick(ofi=None, obi=0.0), None, cfg)
    assert row[8] == 0 and row[9] == 0
