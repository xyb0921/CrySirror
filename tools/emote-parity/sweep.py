"""Run the Kimaten viewer inventory through both fixed-clock portrait probes."""
import argparse
import csv
import json
import os
from pathlib import Path
import subprocess
import sys

SUITS = ("00", "01", "02", "03", "10", "11", "20", "21", "30", "31", "40", "41")
# The original viewer excludes one internal timeline per group of 46.
ACTIONS = [i for i in range(184) if i % 46 != 29]


def inventory(suite):
    if suite == "actions":
        yield "actions", "TA10_H0007.PSB", [(i, 0, 0, False) for i in range(180)]
        return
    for outfit, suit in enumerate(SUITS):
        for side, prefix in enumerate(("TA", "TB")):
            for bank, group in enumerate(("0007", "0813")):
                i = outfit * 4 + side * 2 + bank
                face = 8 + i // 2 % 6 if bank else i // 2 % 8
                name = f"{prefix}{suit}_H{group}"
                faces = [face]
                if suite == "expressions":
                    faces = range(8, 14) if bank else range(8)
                yield name, name + ".PSB", [(i * 13 % 180, f, i % 3, bool(i % 3)) for f in faces]


def plan_for(rows):
    steps = []
    last_action = last_overlays = None
    for action, face, stance, blush in rows:
        step = {"frames": 30, "samples": [30], "images": [30]}
        if action != last_action:
            step["action"] = ACTIONS[action]
            if last_action is not None and ACTIONS[last_action] % 46 in (0, 1, 10):
                step["stop_previous"] = True
        overlays = [face if face < 8 else face - 7,
                    (10 if face < 8 else 9) + stance, (8 if face < 8 else 7) + int(blush)]
        if overlays != last_overlays:
            step["overlays"] = overlays
        last_action, last_overlays = action, overlays
        steps.append(step)
    return {"coord": [0, 221], "scale": 0.51, "steps": steps}


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("suite", choices=("actions", "rigs", "expressions"))
    for name in ("models", "native", "cs", "output"):
        ap.add_argument(name, type=Path)
    args = ap.parse_args()
    native, cs, root, out = [p.resolve() for p in (args.native, args.cs, args.models, args.output)]
    out.mkdir()
    env = os.environ.copy()
    env["PATH"] = os.pathsep.join([str(native.parent / "lib"), str(native.parent / "lib/x64"), env["PATH"]])
    with (out / "matrix.csv").open("x", encoding="utf-8", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(["psb", "input_sha256", "viewer_action", "main_index", "face_index",
                         "stance", "blush", "elapsed_ms", "region_rgb_mae",
                         "silhouette_missing_pixels", "silhouette_extra_pixels", "diff_variables", "diff_weights"])
        for name, model, rows in inventory(args.suite):
            case = out / name
            case.mkdir()
            prepared = case / "prepared.psb"
            subprocess.run([native, "--prepare", root / model, prepared], env=env, check=True)
            plan = case / "plan.json"
            plan.write_text(json.dumps(plan_for(rows)), encoding="utf-8")
            report = case / "report"
            subprocess.run([sys.executable, Path(__file__).with_name("compare.py"), plan, native, cs, report,
                            "--model", prepared, "--region", "450", "40", "820", "440"], check=True)
            result = json.loads((report / "comparison.json").read_text(encoding="utf-8"))
            for (action, face, stance, blush), frame in zip(rows, result["samples"], strict=True):
                if frame["action"][0] != frame["action"][1]:
                    raise ValueError(f"timeline label mismatch for {model} action {action + 1}")
                writer.writerow([model, result["model_sha256"], action + 1, ACTIONS[action], face, stance,
                                 blush, frame["elapsed_ms"], frame["region_rgb_mae"],
                                 frame["silhouette_missing_pixels"], frame["silhouette_extra_pixels"],
                                 len(frame["variable_differences"]), len(frame["weight_differences"])])
            stream.flush()


if __name__ == "__main__":
    main()
