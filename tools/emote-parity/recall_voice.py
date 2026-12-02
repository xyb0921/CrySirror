"""Check Kimaten recall voice repeat through the normal player and a private save root."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess

from compare import digest


def click(frame, x, y):
    return [{"frame": frame, "pressed": ["mouse_left"], "down": ["mouse_left"], "pointer": [x, y]},
            {"frame": frame + 1, "down": [], "pointer": [x, y]}]


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("player", type=Path)
    cli.add_argument("game", type=Path)
    cli.add_argument("system_record", type=Path, help="local FLAG000 with the fourth recall unlocked")
    cli.add_argument("output", type=Path, help="new private directory for state and diagnostics")
    args = cli.parse_args()
    player, game, record, out = (v.resolve() for v in
                                  (args.player, args.game, args.system_record, args.output))
    data = record.read_bytes()
    if len(data) != 14848 or not data.startswith(b"flagini.mes\0") or data[0xfcc] == 0:
        cli.error("the supplied original record does not unlock the fourth recall")
    source_hash = digest(record)
    out.mkdir()
    start = click(105, 831, 690) + click(145, 407, 684) + click(210, 455, 392)
    replay = start + click(610, 805, 700)
    results = []
    for name, events, page, repeating in [
        ("on", replay, 0, True),
        ("off", replay + click(710, 805, 700), 0, False),
        ("advance", replay + click(710, 700, 500), 1, False),
    ]:
        folder = out / name
        save = folder / "state/silky/local-installed/save"
        save.mkdir(parents=True)
        shutil.copyfile(record, save / "FLAG000")
        track = folder / "input.json"
        track.write_text(json.dumps(events), encoding="utf-8")
        with (folder / "stdout.json").open("xb") as report, (folder / "stderr.log").open("xb") as log:
            subprocess.run([player, "play", game, "--data-dir", folder / "state", "--headless",
                            "--no-audio", "--frames", "840", "--input-track", track,
                            "--capture", folder / "capture.png"], cwd=folder,
                           env=dict(os.environ, CRYSIRROR_OFFSCREEN_PACING_MS="4"),
                           stdout=report, stderr=log, check=True)
        native = json.loads((folder / "stdout.json").read_bytes())["runtime"]["sessions"][0]["native"]
        voice_starts = native["audio_prepared"][1]
        # The 730 ms first clip has at most six starts in the 230-update
        # repeat window, in addition to its initial scripted playback.
        passed = (native["phase"] == "recall" and native["portrait"] == "silky/data/HG010800_0.PSB"
                  and native["message"] == page and native["voice_repeat"] is repeating
                  and (not repeating or 3 <= voice_starts <= 7))
        results.append(dict(case=name, passed=passed, phase=native["phase"],
                            page=native["message"], repeating=native["voice_repeat"],
                            voice_preparations=voice_starts))
    receipt = dict(player_sha256=digest(player), system_record_sha256=source_hash, cases=results)
    (out / "result.json").write_text(json.dumps(receipt, indent=2), encoding="utf-8")
    return int(digest(record) != source_hash or any(not case["passed"] for case in results))


if __name__ == "__main__":
    raise SystemExit(main())
