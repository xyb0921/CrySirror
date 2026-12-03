"""Check the authored standing dismissal, single-option wait and two-object CG presentation."""
import argparse
import json
from pathlib import Path

from compare import digest
from recall_transition import press, run


def click(frame, x, y):
    return [{"frame": frame, "pointer": [x, y], "pressed": ["mouse_left"], "down": ["mouse_left"]},
            {"frame": frame + 1, "pointer": [x, y], "down": []}]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("player", "game", "output"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    player, game, out = (p.resolve() for p in (args.player, args.game, args.output))
    out.mkdir()
    results = []

    def case(name, scene, start, frames, events, animate):
        row = run(player, game, out, name, scene, start, frames, events, animate)
        results.append(row)
        return row

    before = case("standing", 3, 205, 410, [], False)
    before["passed"] = before["message"] == 205 and before["model"] == "silky/data/TA00_H0007.PSB"
    for name, animate in (("closeup-still", False), ("closeup-animated", True)):
        row = case(name, 3, 205, 470, press(420), animate)
        row["passed"] = (row["message"] == 206 and row["model"] is None and row["previous"] is None
                         and row["background"] == "silky/layer/HG010600_00.AKB"
                         and not any(row["targets"].values()))

    wait = case("choice-waits", 2, 80, 530, press(420) + click(465, 150, 150) + press(490, "ctrl"), False)
    wait["passed"] = wait["message"] == 81 and bool(wait["choice"])
    for name, event in (("choice-click", click(450, 640, 240)), ("choice-enter", press(450))):
        row = case(name, 2, 80, 510, press(420) + event, False)
        row["passed"] = row["message"] == 82 and row["choice"] is None

    # Decode time is wall-clock dependent. Probe across the replacement and
    # require an actual intermediate opacity on a live pair of GPU objects.
    overlap = False
    for offset in (24, 48, 72, 96, 120, 144, 168, 192, 216, 240):
        row = case(f"incoming-{offset}", 8, 12, 420 + offset, press(420), True)
        ramp = row["ramp"]
        if ramp and 0 < ramp["step"] < ramp["steps"]:
            overlap = (ramp["from"] == 0 and ramp["to"] == 255 and ramp["steps"] == 32
                       and row["message"] == 13 and row["previous"] == "silky/data/HG011500_0.PSB"
                       and row["model"] == "silky/data/HG011500_1.PSB" and row["targets"]["layer_color_targets"] == 2)
            row["passed"] = overlap
            break
    settled = case("incoming-finished", 8, 12, 900, press(420), True)
    settled["passed"] = (settled["message"] == 13 and settled["previous"] is None
                         and settled["ramp"] is None and settled["targets"]["layer_color_targets"] == 1)
    passed = overlap and all(row.get("passed", True) for row in results)
    (out / "summary.json").write_text(json.dumps(
        {"player_sha256": digest(player), "passed": passed, "cases": results}, indent=2), encoding="utf-8")
    for row in results:
        print(row["case"], row.get("passed", "sample"), row["message"], row["targets"], flush=True)
    return int(not passed)


if __name__ == "__main__":
    raise SystemExit(main())
