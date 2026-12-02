"""Measure the installed fourth recall on the offscreen WGPU path, with private saves."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess

from compare import digest
from recall_voice import click


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("player", type=Path)
    cli.add_argument("game", type=Path)
    cli.add_argument("system_record", type=Path)
    cli.add_argument("output", type=Path, help="new private directory, including interval captures")
    args = cli.parse_args()
    player, game, record, out = (p.resolve() for p in
                                 (args.player, args.game, args.system_record, args.output))
    flags = record.read_bytes()
    if len(flags) != 14848 or not flags.startswith(b"flagini.mes\0") or not flags[0xfcc]:
        cli.error("the fourth recall must be unlocked in the supplied system record")
    initial_hash = digest(record)
    out.mkdir()
    enter = click(105, 831, 690) + click(145, 407, 684) + click(210, 455, 392)
    events = list(enter)
    cases = [("active", list(events), 770, True)]
    for cycle in range(3):
        frame = 780 + cycle * 660
        events.extend([{"frame": frame, "pressed": ["escape"], "down": ["escape"]},
                       {"frame": frame + 1, "down": []}])
        events.extend(click(frame + 45, 550, 356))
        if cycle == 2:
            cases.append(("third_exit", list(events), frame + 125, False))
        events.extend(click(frame + 155, 455, 392))
    cases.append(("reentered", events, frame + 530, True))
    results = []
    for name, track, frames, active in cases:
        folder = out / name
        save = folder / "state/silky/local-installed/save"
        save.mkdir(parents=True)
        shutil.copyfile(record, save / "FLAG000")
        input_path = folder / "input.json"
        input_path.write_text(json.dumps(track), encoding="utf-8")
        profile_path = folder / "profile.json"
        with (folder / "stdout.json").open("xb") as log, (folder / "stderr.log").open("xb") as err:
            subprocess.run([player, "play", game, "--data-dir", folder / "state", "--headless",
                            "--no-audio", "--frames", str(frames), "--input-track", input_path,
                            "--capture", folder / "capture.png", "--profile", profile_path],
                           cwd=folder, check=True, stdout=log, stderr=err,
                           env=dict(os.environ, CRYSIRROR_OFFSCREEN_PACING_MS="4",
                                    CRYSIRROR_HEADLESS_CAPTURE_EVERY="16"))
        report = json.loads((folder / "stdout.json").read_bytes())
        native = report["runtime"]["sessions"][0]["native"]
        profile = json.loads(profile_path.read_bytes())["engine_profile"]
        counts = profile["puppets"]
        phases = []
        changes = profile["puppet_resource_changes"]
        for change in changes:
            live = change["counts"]["output_textures"] > 0
            if not phases or phases[-1] != live:
                phases.append(live)
        expected_phases = [False, True] if name == "active" else [False, True] * 3 + [False]
        if name == "reentered":
            expected_phases.append(True)
        times = {s["name"]: s for s in profile["timings"]["stages"] if s["name"].startswith("gpu:")}
        expected = {"layer_color_targets": 1, "layer_stencil_targets": 1, "coverage_targets": 1,
                    "destination_copies": 1, "referenced_sources": 4, "output_textures": 1}
        if not active:
            expected = dict.fromkeys(expected, 0)
        passed = (native["phase"] == ("recall" if active else "recallmenu") and
                  native["portrait"] == ("silky/data/HG010800_0.PSB" if active else None) and
                  native["message"] == 0 and counts == expected and not report["window_created"] and
                  phases == expected_phases and not profile["resource_changes_dropped"] and
                  profile["gpu_timestamps_enabled"] and not profile["gpu_samples_failed"] and
                  all(times.get(stage, {}).get("p50_us", 0) > 0 for stage in ("gpu:puppet", "gpu:frame")))
        results.append(dict(case=name, frames=frames, passed=passed, phase=native["phase"],
                            counts=counts, changes=changes, timings=times, gpu=profile["gpu"],
                            samples_dropped=profile["gpu_samples_dropped"]))
        print(name, passed, counts, flush=True)
    receipt = dict(player_sha256=digest(player), system_record_sha256=initial_hash,
                   source_record_unchanged=digest(record) == initial_hash, cases=results)
    (out / "results.json").write_text(json.dumps(receipt, indent=2), encoding="utf-8")
    return int(not receipt["source_record_unchanged"] or any(not row["passed"] for row in results))


if __name__ == "__main__":
    raise SystemExit(main())
