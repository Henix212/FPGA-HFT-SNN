from dataclasses import dataclass

@dataclass
class EncodingConfig:
    version: int
    obi_th: float
    ofi_th: float
    dmid_th: float
    spread_ticks_max: int
    inv_warn: float
    inv_max: float
    ofi_scale: float
    dmid_scale: float
    inventory_enabled: bool


def clip(x, lo, hi):
    return max(lo, min(hi, x))

def ofi_norm(ofi, ofi_scale):
    if ofi is None:
        return 0.0

    return clip(ofi / ofi_scale, -1.0, 1.0)

def dmid_norm(delta_mid, dmid_scale):

    return clip(delta_mid / dmid_scale, -1.0, 1.0)

def load_encoding_config(cfg_dict) -> EncodingConfig:
    enc = cfg_dict["encoding"]
    th = enc["thresholds"]
    norm = enc["normalization"]
    return EncodingConfig(
        version=enc["version"],
        obi_th=th["obi"],
        ofi_th=th["ofi"],
        dmid_th=th["dmid"],
        spread_ticks_max=th["spread_ticks_max"],
        inv_warn=th["inv_warn"],
        inv_max=th["inv_max"],
        ofi_scale=norm["ofi_scale"],
        dmid_scale=norm["dmid_scale"],
        inventory_enabled=norm["inventory_enabled"],
    )

