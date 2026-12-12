"""Makes the Mazatlán masters (3840x2160 PNG) from the original photos listed in docs/wallpaper.md.

Run from the repository root, with the downloaded originals saved as <id>.jpg in one folder:
    uv run --with pillow tools/wallpaper/build_mazatlan_masters.py <folder>
"""
import sys
from pathlib import Path

from PIL import Image

MASTERS = Path(__file__).resolve().parent / "masters"

# Where the 16:9 crop sits in the photo, from 0 (top) to 1 (bottom); wider photos are cropped at the sides, centered.
CROP = {
    "mzt_isla": 0.5,
    "mzt_faro": 0.5,
    "mzt_olas_altas": 0.5,
    "mzt_machado": 0.35,
    "mzt_atardecer": 0.45,
    "mzt_malecon": 0.35,
}

for name, anchor in CROP.items():
    photo = Image.open(Path(sys.argv[1]) / f"{name}.jpg").convert("RGB")
    w, h = photo.size
    cw, ch = min(w, round(h * 16 / 9)), min(h, round(w * 9 / 16))
    if cw < 3840 or ch < 2160:
        raise SystemExit(f"{name}: the 16:9 crop is {cw}x{ch}, smaller than 3840x2160")
    x, y = (w - cw) // 2, round((h - ch) * anchor)
    master = photo.resize((3840, 2160), Image.Resampling.LANCZOS, box=(x, y, x + cw, y + ch))
    master.save(MASTERS / f"{name}.png", optimize=True)
    print(f"{name}: {w}x{h} -> crop {cw}x{ch}+{x}+{y}")
