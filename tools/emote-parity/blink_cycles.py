"""Compare autonomous eye-controller curves separately from their random start times."""
import argparse
import json
from pathlib import Path


def cycles(path, variable, rest):
    rows = [json.loads(line) for line in path.read_text(encoding="utf-8-sig").splitlines()]
    if not rows or rows[0]["values"][variable] != rest:
        raise ValueError(f"{path} must start with the eye at rest")
    active = []
    complete = []
    for previous, row in zip(rows, rows[1:]):
        if previous["stage"] != row["stage"] or previous["frame"] + 1 != row["frame"]:
            raise ValueError(f"{path} needs a single stage sampled on every update")
        value = row["values"][variable]
        if value != rest or active:
            active.append((row["elapsed_ms"] - previous["elapsed_ms"], value, row["frame"]))
        if value == rest and active:
            complete.append(active)
            active = []
    return complete


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("native", type=Path)
    parser.add_argument("cs", type=Path)
    parser.add_argument("--variable", default="face_eye_open")
    parser.add_argument("--rest", type=float, default=0)
    args = parser.parse_args()
    native, cs = [cycles(p, args.variable, args.rest) for p in (args.native, args.cs)]
    matches = []
    for a in native:
        for b in cs:
            # Align only the observed transition from rest. The complete vector
            # of update intervals, including the reopening sample, must agree.
            if [x[0] for x in a] == [x[0] for x in b]:
                matches.append({"native_frame": a[0][2], "cs_frame": b[0][2],
                                "updates": len(a), "max_error": max(abs(x[1] - y[1]) for x, y in zip(a, b))})
    print(json.dumps({"variable": args.variable,
                      "native_onsets": [a[0][2] for a in native],
                      "cs_onsets": [b[0][2] for b in cs],
                      "matching_update_sequences": matches}, indent=2))
    if not matches:
        raise SystemExit("no cycles with identical update intervals")


if __name__ == "__main__":
    main()
