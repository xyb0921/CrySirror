"""Compare an original-window recording with an ordered desktop replay on a fixed canvas."""
import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image


def chronological_matches(cost):
    """Minimize total error without matching a later reference to an earlier frame."""
    score = cost[0].copy()
    parents = []
    for row in cost[1:]:
        best = 0
        previous = []
        for j in range(len(row)):
            if score[j] < score[best]:
                best = j
            previous.append(best)
        parents.append(previous)
        score = row + score[previous]
    path = [int(np.argmin(score))]
    for previous in reversed(parents):
        path.append(previous[path[-1]])
    return path[::-1]


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("native", type=Path, help="directory of original 465 x 495 client crops")
    p.add_argument("pattern", help="glob selecting a single action, in chronological filename order")
    p.add_argument("desktop", type=Path, help="headless capture prefix, before -000000.png")
    p.add_argument("click_frame", type=int)
    p.add_argument("last_frame", type=int, help="inclusive")
    p.add_argument("output", type=Path)
    p.add_argument("--stride", type=int, default=2)
    args = p.parse_args()
    native = sorted(args.native.glob(args.pattern))
    if not native or args.stride < 1 or not 0 <= args.click_frame <= args.last_frame:
        p.error("empty reference or invalid desktop frame interval")
    frames = list(range(args.click_frame, args.last_frame + 1, args.stride))
    capture = (460, 15, 925, 510)
    face = (115, 150, 360, 305)

    def read(path, full_canvas):
        with Image.open(path) as img:
            expected = (1280, 720) if full_canvas else (465, 495)
            if img.size != expected:
                raise ValueError(f"{path} has dimensions {img.size}, expected {expected}")
            return np.array((img.crop(capture) if full_canvas else img).convert("RGB"), dtype=np.int16)

    paths = [args.desktop.with_name(f"{args.desktop.name}-{frame:06}.png") for frame in frames]
    ref = [read(path, False) for path in native]
    coarse = np.stack([read(path, True)[::6, ::6].copy() for path in paths])
    cost = np.array([np.abs(coarse - img[::6, ::6]).mean(axis=(1, 2, 3)) for img in ref])
    rows = []
    for img, path, j in zip(ref, native, chronological_matches(cost), strict=True):
        error = np.abs(img - read(paths[j], True))
        l, t, r, b = face
        rows.append({"native": path.name, "desktop_frame": frames[j],
                     "post_click_frames": frames[j] - args.click_frame,
                     "face_rgb_mae": float(error[t:b, l:r].mean())})
    report = {"client_crop": capture, "face_within_crop": face, "samples": rows,
              "median_face_rgb_mae": float(np.median([row["face_rgb_mae"] for row in rows]))}
    with args.output.open("x", encoding="utf-8") as stream:
        json.dump(report, stream, indent=2)


if __name__ == "__main__":
    main()
