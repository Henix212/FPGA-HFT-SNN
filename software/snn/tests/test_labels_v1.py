import numpy as np

from snn_labels.labels import HOLD, BUY, SELL, LabelConfig, label_session


def _cfg(horizon=2, kappa=1.0):
    return LabelConfig(version=1, horizon=horizon, kappa=kappa, drop_tail=True)


def test_label_buy_sell_hold():
    ticks = [
        {"seq": 0, "mid": 100, "spread": 10},
        {"seq": 1, "mid": 100, "spread": 10},
        {"seq": 2, "mid": 130, "spread": 10},  # +30 from seq0 > 10 → BUY at 0
        {"seq": 3, "mid": 70, "spread": 10},   # -30 from seq1 < -10 → SELL at 1
        {"seq": 4, "mid": 101, "spread": 10},
    ]
    labels, valid, seqs = label_session(ticks, _cfg(horizon=2))
    assert seqs.tolist() == [0, 1, 2, 3, 4]
    assert valid.tolist() == [True, True, True, False, False]
    assert labels[0] == BUY   # mid[2]-mid[0] = +30 > 10
    assert labels[1] == SELL  # mid[3]-mid[1] = -30 < -10
    assert labels[2] == SELL  # mid[4]-mid[2] = -29 < -10
    assert labels[3] == -1 and labels[4] == -1


def test_drop_tail_all_invalid_if_short():
    ticks = [{"seq": i, "mid": 100, "spread": 1} for i in range(3)]
    labels, valid, _ = label_session(ticks, _cfg(horizon=5))
    assert valid.sum() == 0
    assert (labels == -1).all()
