"""Choose an intermediate blink sample for each stage using the native trace."""
import argparse
import json
from pathlib import Path

from compare import trace


def sample_stages(plan, reference=None):
    """In record mode request all getters. In replay mode retain one image per stage."""
    for stage, step in enumerate(plan["steps"]):
        count = step["frames"]
        if count < 1:
            raise ValueError(f"stage {stage} has no animation updates")
        ticks = range(1, count + 1)
        if reference is None:
            step.update(samples=list(ticks), images=[])
            continue
        openness = {t: reference[stage, t]["values"]["face_eye_open"] for t in ticks}
        partial = [t for t in ticks if t < count and 0 < openness[t] < 10]
        # Prefer the half-open lid and take the earliest observation in a tie.
        # For holds, sample the midpoint of the viewer's 24-update crossfade.
        chosen = min(partial, key=lambda t: (abs(openness[t] - 5), t)) if partial else min(12, count)
        step.update(samples=[chosen], images=[chosen])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("plan", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--native-trace", type=Path, help="native output directory with every update recorded")
    args = parser.parse_args()
    plan = json.loads(args.plan.read_text(encoding="utf-8-sig"))
    sample_stages(plan, trace(args.native_trace) if args.native_trace else None)
    with args.output.open("x", encoding="utf-8") as stream:
        json.dump(plan, stream, indent=2)


if __name__ == "__main__":
    main()
