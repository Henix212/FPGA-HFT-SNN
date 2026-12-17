from pathlib import Path
import argparse
import json

import numpy as np
import yaml

from snn_encode.norm import dmid_norm, load_encoding_config, ofi_norm


def load_config(path):
    with Path(path).open() as f:
        data = yaml.safe_load(f)
    return load_encoding_config(data)


def iter_ticks(path):
    with Path(path).open() as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            yield json.loads(line)


def encode_one(tick, prev, cfg):
    s = np.zeros(16, dtype=np.uint8)
    event = tick["event"]

    if event == "DEPTH" and prev is not None:
        bid_px, bid_qty = tick["bid_px"], tick["bid_qty"]
        ask_px, ask_qty = tick["ask_px"], tick["ask_qty"]
        p_bid_px, p_bid_qty, p_ask_px, p_ask_qty = prev

        if bid_px > p_bid_px or (bid_px == p_bid_px and bid_qty > p_bid_qty):
            s[0] = 1
        if bid_px < p_bid_px or (bid_px == p_bid_px and bid_qty < p_bid_qty):
            s[1] = 1
        if ask_px < p_ask_px or (ask_px == p_ask_px and ask_qty > p_ask_qty):
            s[2] = 1
        if ask_px > p_ask_px or (ask_px == p_ask_px and ask_qty < p_ask_qty):
            s[3] = 1

    elif event == "TRADE":
        if tick.get("trade_buyer_maker") is False:
            s[4] = 1
        elif tick.get("trade_buyer_maker") is True:
            s[5] = 1

    obi = tick["obi"]
    ofi_n = ofi_norm(tick.get("ofi"), cfg.ofi_scale)
    dmid_n = dmid_norm(tick["delta_mid"], cfg.dmid_scale)

    if obi > cfg.obi_th:
        s[6] = 1
    if obi < -cfg.obi_th:
        s[7] = 1
    if ofi_n > cfg.ofi_th:
        s[8] = 1
    if ofi_n < -cfg.ofi_th:
        s[9] = 1
    if tick["spread"] <= cfg.spread_ticks_max:
        s[10] = 1
    if dmid_n > cfg.dmid_th:
        s[11] = 1
    if dmid_n < -cfg.dmid_th:
        s[12] = 1

    if cfg.inventory_enabled:
        # V1: unused — reserved for later inventory channels 13–15
        pass

    new_prev = (tick["bid_px"], tick["bid_qty"], tick["ask_px"], tick["ask_qty"])
    return s, new_prev


def encode_session(ticks, cfg):
    prev = None
    rows = []
    seqs = []
    for tick in ticks:
        row, prev = encode_one(tick, prev, cfg)
        rows.append(row)
        seqs.append(tick["seq"])
    spikes = np.stack(rows).astype(np.uint8)
    seqs = np.asarray(seqs, dtype=np.int64)
    return spikes, seqs


def save_spikes(out_path, spikes, seqs, cfg):
    out = Path(out_path)
    out.parent.mkdir(parents=True, exist_ok=True)
    np.savez_compressed(
        out,
        spikes=spikes,
        seq=seqs,
        encoding_version=np.int32(cfg.version),
        ofi_scale=np.float64(cfg.ofi_scale),
        dmid_scale=np.float64(cfg.dmid_scale),
        obi_th=np.float64(cfg.obi_th),
        ofi_th=np.float64(cfg.ofi_th),
        dmid_th=np.float64(cfg.dmid_th),
        spread_ticks_max=np.int64(cfg.spread_ticks_max),
    )


def main(argv=None):
    p = argparse.ArgumentParser(description="Encode ticks.jsonl → spikes.npz (V1)")
    p.add_argument("--ticks", required=True, help="Path to ticks.jsonl")
    p.add_argument("--config", required=True, help="Path to snn.yaml")
    p.add_argument("--out", required=True, help="Output spikes.npz path")
    args = p.parse_args(argv)

    cfg = load_config(args.config)
    spikes, seqs = encode_session(iter_ticks(args.ticks), cfg)
    save_spikes(args.out, spikes, seqs, cfg)
    print(f"wrote {args.out} shape={spikes.shape} dtype={spikes.dtype}")


if __name__ == "__main__":
    main()
