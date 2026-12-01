"""Join the Kimaten structural suite and separately sampled reference comparisons."""
import argparse
import csv
import json
import re
from collections import defaultdict
from pathlib import Path

from sweep import ACTIONS, SUITS


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("structural_log", type=Path)
    parser.add_argument("action_sweep", type=Path, help="180-row fixed-clock CSV")
    parser.add_argument("rig_sweep", type=Path, help="48-row fixed-clock CSV")
    parser.add_argument("viewer_actions", type=Path, help="180 original-window action comparisons")
    parser.add_argument("viewer_rigs", type=Path, help="48 original-window outfit/view/expression comparisons")
    parser.add_argument("output", type=Path)
    parser.add_argument("--expressions", type=Path, help="336-row fixed-clock expression sweep")
    args = parser.parse_args()
    log = args.structural_log.read_text(encoding="utf-8-sig")
    if not re.search(r"test \S*all_standing_models_and_action_indices \.\.\. ok", log):
        parser.error("structural inventory has no passing result in this log")
    models = [f"T{side}{suit}_H{bank}.PSB" for suit in SUITS for side in "AB" for bank in ("0007", "0813")]
    blue = "TA10_H0007.PSB"
    expected_actions = set(range(1, len(ACTIONS) + 1))
    seen_actions, seen_rigs, seen_expressions = [], [], []
    driver, viewer, expressions = defaultdict(list), defaultdict(list), defaultdict(list)
    sweeps = [(args.action_sweep, "actions"), (args.rig_sweep, "rigs")]
    if args.expressions:
        sweeps.append((args.expressions, "expressions"))
    for source, suite in sweeps:
        with source.open(encoding="utf-8-sig", newline="") as f:
            for row in csv.DictReader(f):
                model, action = row["psb"], int(row["viewer_action"])
                if model not in models or action not in expected_actions or int(row["main_index"]) != ACTIONS[action - 1]:
                    parser.error(f"invalid driver comparison {model}, action {action}")
                face = int(row["face_index"])
                value = f"f{face:02}={float(row['region_rgb_mae']):.3f}"
                if suite == "expressions":
                    seen_expressions.append((model, face))
                    expressions[model, action].append(value)
                    continue
                if suite == "actions":
                    if model != blue:
                        parser.error("unexpected model in blue action sweep")
                    seen_actions.append(action)
                else:
                    seen_rigs.append(model)
                driver[model, action].append(value)
    def require_inventory(values, expected):
        if len(values) != len(expected) or set(values) != expected:
            parser.error("missing or duplicate inventory entries")
    require_inventory(seen_actions, expected_actions)
    require_inventory(seen_rigs, set(models))
    if args.expressions:
        require_inventory(seen_expressions, {
            (model, face) for model in models
            for face in (range(8) if "0007" in model else range(8, 14))
        })
    for source, is_actions in [(args.viewer_actions, True), (args.viewer_rigs, False)]:
        seen = []
        for row in json.loads(source.read_text(encoding="utf-8-sig")):
            case = row["case"]
            if is_actions:
                action = int(re.fullmatch(r"action(\d+)", case)[1])
                model, face = blue, 0
                seen.append(action)
            else:
                suit, side, face, action = map(int, re.fullmatch(r"suit(\d+)-side([01])-f(\d+)-a(\d+)", case).groups())
                model = f"T{'AB'[side]}{SUITS[suit]}_H{'0007' if face < 8 else '0813'}.PSB"
                seen.append(model)
            if not 0 <= face < 14 or action not in expected_actions:
                parser.error(f"invalid Viewer comparison {case}")
            viewer[model, action].append(f"f{face:02}={row['face_mae_median']:.2f}")
        require_inventory(seen, expected_actions if is_actions else set(models))
    with args.output.open("x", encoding="utf-8", newline="") as f:
        writer = csv.writer(f)
        header = ["model", "viewer_action", "main_index", "structural_result", "structural_face",
                  "driver_face_and_fixed_region_mae", "original_viewer_face_and_median_mae"]
        if args.expressions:
            header.append("driver_expression_and_fixed_region_mae")
        writer.writerow(header)
        for model in models:
            for i, main_index in enumerate(ACTIONS):
                face = i % 8 if "0007" in model else 8 + i % 6
                key = model, i + 1
                row = [model, i + 1, main_index, "pass", face, "|".join(driver[key]), "|".join(viewer[key])]
                if args.expressions:
                    row.append("|".join(expressions[key]))
                writer.writerow(row)


if __name__ == "__main__":
    main()
