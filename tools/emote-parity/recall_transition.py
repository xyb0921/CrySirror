"""Replay the eighth Kimaten recall's first native CG hide through the desktop adapter."""
import argparse
import json
import os
from pathlib import Path
import subprocess

from compare import digest


def run(player, game, out, name, scene, message, frames, events, animate=True):
    folder = out / name
    state = folder / "state"
    root = state / "silky/local-installed"
    (root / "cache").mkdir(parents=True)
    (root / "save").mkdir()
    (root / "cache/kimaten-local-review.json").write_text(
        json.dumps({"scene": scene, "message": message}), encoding="utf-8")
    (root / "save/silky-reading-v1.json").write_text(
        json.dumps({"progressive": False, "cg_animation": animate}), encoding="utf-8")
    path = folder / "input.json"
    path.write_text(json.dumps(events), encoding="utf-8")
    with (folder / "report.json").open("xb") as log, (folder / "stderr.log").open("xb") as err:
        subprocess.run([player, "play", game, "--headless", "--no-audio", "--data-dir", state,
                        "--frames", str(frames), "--input-track", path, "--capture", folder / "image.png"],
                       cwd=folder, check=True, stdout=log, stderr=err,
                       env=dict(os.environ, CRYSIRROR_OFFSCREEN_PACING_MS="4"))
    report = json.loads((folder / "report.json").read_bytes())
    n = report["runtime"]["sessions"][0]["native"]
    return dict(case=name, phase=n["phase"], message=n["message"], model=n["portrait"],
                background=n["background"], ramp=n["recall_opacity_ramp"],
                previous=n.get("recall_previous_portrait"), choice=n.get("recall_choice"),
                targets=report["stats"]["profile"]["puppets"])


def press(frame, key="enter"):
    return [{"frame": frame, "down": [key], "pressed": [key]}, {"frame": frame + 1, "down": []}]


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("player", type=Path)
    cli.add_argument("game", type=Path)
    cli.add_argument("output", type=Path)
    args = cli.parse_args()
    exe, game, out = (p.resolve() for p in (args.player, args.game, args.output))
    out.mkdir()
    early, middle, after, fast, still, end = results = [
        run(exe, game, out, name, scene, message, frames, press(420, key), animate)
        for name, scene, message, frames, key, animate in [
            ("early", 8, 123, 428, "enter", True), ("middle", 8, 123, 443, "enter", True),
            ("after", 8, 123, 490, "enter", True), ("fast", 8, 123, 428, "ctrl", True),
            ("still", 8, 123, 428, "enter", False), ("end", 4, 180, 490, "enter", True),
        ]
    ]
    for row in (early, middle):
        r = row["ramp"]
        row["passed"] = (row["message"] == 123 and row["model"] == "silky/data/HG011500_2.PSB"
                         and r is not None and r["source_pc"] == 0xa5d2 and r["steps"] == 32
                         and r["from"] == 255 and r["to"] == 0 and 0 < r["step"] < 32)
    if early["passed"] and middle["passed"]:
        middle["passed"] = early["ramp"]["step"] < middle["ramp"]["step"]
    for row in (after, fast, still):
        row["passed"] = (row["phase"] == "recall" and row["message"] == 124 and row["model"] is None
                         and row["background"] == "silky/layer/HG011500_32.AKB" and row["ramp"] is None
                         and not any(row["targets"].values()))
    end["passed"] = end["phase"] == "recallmenu" and end["model"] is None and not any(end["targets"].values())
    (out / "summary.json").write_text(json.dumps({"player_sha256": digest(exe), "cases": results}, indent=2),
                                     encoding="utf-8")
    for row in results:
        print(row["case"], row["passed"], row["message"], row["ramp"])
    return int(any(not row["passed"] for row in results))


if __name__ == "__main__":
    raise SystemExit(main())
