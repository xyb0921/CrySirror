"""Compare a native mask's fractional edge pixels on an unchanged logical canvas."""
import argparse
import base64
from io import BytesIO
import json
from pathlib import Path

import numpy as np
from PIL import Image


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("state", type=Path, help="d3dretrace --dump-format=json -D DRAW output")
    parser.add_argument("reference", type=Path)
    parser.add_argument("candidates", type=Path, nargs="+")
    parser.add_argument("--region", type=int, nargs=4, required=True, metavar=("X0", "Y0", "X1", "Y1"))
    parser.add_argument("--binding", default="PS_RESOURCE_1_LEVEL_0")
    parser.add_argument("--channel", choices=("R", "G", "B", "A"), default="G")
    args = parser.parse_args()
    # apitrace includes literal newlines in the base64 image strings.
    state = json.loads(args.state.read_text(encoding="utf-8-sig"), strict=False)
    bound = state["textures"][args.binding]
    with Image.open(BytesIO(base64.b64decode(bound["__data__"]))) as tex:
        mask = np.asarray(tex.getchannel(args.channel))
    x0, y0, x1, y1 = args.region
    if not (0 <= x0 < x1 <= mask.shape[1] and 0 <= y0 < y1 <= mask.shape[0]):
        parser.error("region outside mask")

    def rgb(path):
        with Image.open(path) as image:
            if image.size != (mask.shape[1], mask.shape[0]):
                parser.error(f"{path} and the mask have different canvases")
            return np.asarray(image.convert("RGB").crop((x0, y0, x1, y1)), dtype=np.int16)

    region = mask[y0:y1, x0:x1]
    edge = (region > 0) & (region < 255)
    if not edge.any():
        parser.error("no fractional coverage in the selected region")
    reference = rgb(args.reference)
    rows = []
    for path in args.candidates:
        delta = np.abs(rgb(path) - reference)
        rows.append({"path": str(path), "region_rgb_mae": float(delta.mean()),
                     "fractional_rgb_mae": float(delta[edge].mean())})
    print(json.dumps({"channel": args.channel, "region": args.region,
                      "fractional_pixels": int(edge.sum()), "fractional_levels": int(np.unique(region[edge]).size),
                      "reference": str(args.reference), "candidates": rows}, indent=2))


if __name__ == "__main__":
    main()
