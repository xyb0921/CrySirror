"""Compare a native draw's sampled atlas to the corresponding decoded Puppet texture."""
import argparse
import base64
from io import BytesIO
import json
from pathlib import Path

import numpy as np
from PIL import Image


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("state", type=Path)
    p.add_argument("frame", type=Path, help="emote_trace frame JSON captured with --textures")
    p.add_argument("part", help="exact frame part id")
    p.add_argument("--binding", default="PS_RESOURCE_0_LEVEL_0")
    args = p.parse_args()
    state = json.loads(args.state.read_text(encoding="utf-8-sig"), strict=False)
    raw = base64.b64decode(state["textures"][args.binding]["__data__"])
    frame = json.loads(args.frame.read_text(encoding="utf-8"))
    part, = [part for part in frame["parts"] if part["id"] == args.part]
    with Image.open(BytesIO(raw)) as image:
        native = np.asarray(image.convert("RGBA"), dtype=np.int16)
    filename = frame["textures"][part["texture"]]
    with Image.open(args.frame.parent / "textures" / filename) as image:
        cs = np.asarray(image.convert("RGBA"), dtype=np.int16)
    if cs.shape != native.shape:
        p.error("bound native atlas and CS atlas dimensions differ")
    extent = np.array(native.shape[1::-1])
    uv = np.asarray(part["uvs"]) * extent
    x0, y0 = np.clip(np.floor(uv.min(axis=0)).astype(int), 0, extent)
    x1, y1 = np.clip(np.ceil(uv.max(axis=0)).astype(int), 0, extent)
    if x1 <= x0 or y1 <= y0:
        p.error("part has no texels inside this atlas")
    error = np.abs(native - cs)
    def stats(delta):
        return {"max_rgba": delta.max(axis=(0, 1)).tolist(),
                "mae_rgba": delta.mean(axis=(0, 1)).tolist()}
    print(json.dumps({"atlas": filename, "part": args.part,
                      "bounds": [int(x) for x in (x0, y0, x1, y1)],
                      "whole": stats(error), "part_bounds": stats(error[y0:y1, x0:x1])}, indent=2))


if __name__ == "__main__":
    main()
