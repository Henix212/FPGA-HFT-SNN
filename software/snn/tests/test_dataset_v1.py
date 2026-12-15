import numpy as np

from snn_data.dataset import SpikeWindowDataset, temporal_split_indices, window_end_indices


def test_window_end_indices():
    valid = np.array([True, True, True, False, False])
    idx = window_end_indices(valid, seq_len=2)
    assert idx.tolist() == [1, 2]


def test_temporal_split():
    idx = np.arange(100)
    tr, va, te = temporal_split_indices(idx, 0.7, 0.15)
    assert len(tr) == 70
    assert len(va) == 15
    assert len(te) == 15
    assert tr[-1] < va[0] < te[0]


def test_dataset_window_label_at_end():
    spikes = np.arange(20 * 16, dtype=np.float32).reshape(20, 16)
    labels = np.arange(20, dtype=np.int64)
    ds = SpikeWindowDataset(spikes, labels, end_indices=[5, 10], seq_len=4)
    x, y = ds[0]
    assert np.asarray(x).shape == (4, 16)
    assert int(y) == 5
    assert np.asarray(x)[0, 0] == spikes[2, 0]
