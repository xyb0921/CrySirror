"""Capture one authored sample in both players and compare its native GPU vertices."""
import argparse
import json
import os
from pathlib import Path
import subprocess

from compare import compare, digest, trace, trace_clock
from d3d9_geometry import compare_geometry


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    for name in ("apitrace", "native", "cs", "model", "plan", "output"):
        cli.add_argument(name, type=Path)
    cli.add_argument("--stage", type=int, default=0)
    cli.add_argument("--frame", type=int, required=True)
    args = cli.parse_args()
    api, native, cs, model, source, dest = (
        getattr(args, key).resolve() for key in ("apitrace", "native", "cs", "model", "plan", "output")
    )
    plan = json.loads(source.read_bytes())
    trace_clock(plan)
    if not 0 <= args.stage < len(plan["steps"]) or not 0 <= args.frame <= plan["steps"][args.stage]["frames"]:
        cli.error("sample outside the plan")
    plan["steps"] = plan["steps"][:args.stage + 1]
    for step in plan["steps"]:
        step.update(samples=[], images=[])
    plan["steps"][-1].update(frames=args.frame, samples=[args.frame], images=[args.frame])
    if plan.get("update_times_ms") is not None:
        updates = sum(step["frames"] for step in plan["steps"])
        plan["update_times_ms"] = plan["update_times_ms"][:updates + 1]
    dest.mkdir()
    sample_plan = dest / "sample.json"
    sample_plan.write_text(json.dumps(plan, indent=2), encoding="utf-8")
    inputs = {key: digest(path) for key, path in (("model", model), ("sample_plan", sample_plan))}
    gpu_trace = dest / "native.trace"
    native_dir, cs_dir = dest / "native", dest / "cs"
    env = os.environ.copy()
    env["PATH"] = os.pathsep.join([str(native.parent / "lib"), str(native.parent / "lib/x64"), env["PATH"]])
    with (dest / "native.log").open("wb") as log:
        subprocess.run([api, "trace", "--api=d3d9", "--output", gpu_trace, native, model, sample_plan, native_dir],
                       cwd=native.parent, env=env, stdout=log, stderr=subprocess.STDOUT, check=True)
    with (dest / "cs.log").open("wb") as log:
        subprocess.run([cs, model, sample_plan, cs_dir], cwd=cs.parent, stdout=log, stderr=subprocess.STDOUT, check=True)
    if inputs != {"model": digest(model), "sample_plan": digest(sample_plan)}:
        raise ValueError("capture inputs changed during the run")
    report = compare(plan, native_dir, cs_dir, [0, 0, 1280, 720])
    sample, = report["samples"]
    if sample["action"][0] != sample["action"][1]:
        raise ValueError(f"native and CS selected different actions: {sample['action']}")
    key = (args.stage, args.frame)
    native_tracks = set(trace(native_dir)[key]["weights"])
    if native_tracks != set(trace(cs_dir)[key]["weights"]):
        raise ValueError("native and CS selected different overlay or action tracks")
    frame = f"{args.stage}-{args.frame}"
    groups = compare_geometry(api, gpu_trace, cs_dir / f"{frame}.json", dest / "geometry")
    report.update(sha256={**inputs, "source_plan": digest(source), "apitrace": digest(api),
                          "native_exe": digest(native), "cs_exe": digest(cs), "gpu_trace": digest(gpu_trace),
                          "native_png": digest(native_dir / f"{frame}.png"), "cs_png": digest(cs_dir / f"{frame}.png")},
                  native_groups=len(groups), unique_uv_matches=sum(g["candidate_count"] == 1 for g in groups))
    (dest / "comparison.json").write_text(json.dumps(report, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
