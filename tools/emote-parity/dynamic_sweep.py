"""Compare local dynamic models at entry, a loop boundary and a track switch."""
import argparse
import json
import math
import os
from pathlib import Path
import subprocess
import sys

from compare import digest


def plan_for(tracks):
    main = [t for t in tracks if not t["difference"]]
    overlays = [t for t in tracks if t["difference"]]
    if not main:
        raise ValueError("model has no main timeline")
    end = main[0]["loop_end"] or main[0]["last_tick"] or 1
    if not math.isfinite(end) or not 0 < end < 2**31 - 1:
        raise ValueError(f"duration outside the native probe frame range: {end}")
    boundary = math.ceil(end)
    samples = sorted({0, 1, 30, max(0, boundary - 1), boundary, boundary + 1})
    first = dict(action=0, frames=max(samples), samples=samples, images=samples, update_zero=True)
    switch = dict(action=len(main)-1, frames=30, samples=[0, 1, 30], images=[0, 1, 30])
    if overlays:
        first["overlays"] = [0]
        switch["overlays"] = [len(overlays)-1]
    return dict(scale=1, coord=[0, 0], steps=[first, switch])


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    for name in ("inventory", "models", "native", "cs", "output"):
        cli.add_argument(name, type=Path)
    args = cli.parse_args()
    native, cs, source, out = (p.resolve() for p in (args.native, args.cs, args.models, args.output))
    out.mkdir()
    env = os.environ.copy()
    env["PATH"] = os.pathsep.join([str(native.parent / "lib"), str(native.parent / "lib/x64"), env["PATH"]])
    inputs = {"native": digest(native), "cs": digest(cs), "inventory": digest(args.inventory)}
    (out / "inputs.json").write_text(json.dumps(inputs, indent=2), encoding="utf-8")
    failures = 0
    with (out / "results.jsonl").open("x", encoding="utf-8", buffering=1) as log:
        for line in args.inventory.read_text(encoding="utf-8-sig").splitlines():
            item = json.loads(line)
            name = item["file"]
            if Path(name).name != name or Path(name).suffix.lower() != ".psb":
                raise ValueError("invalid model filename")
            case = out / Path(name).stem
            case.mkdir()
            record = dict(file=name)
            try:
                model = source / name
                record["source_sha256"] = digest(model)
                prepared = case / "prepared.psb"
                with (case / "prepare.log").open("xb") as output:
                    subprocess.run([native, "--prepare", model, prepared], cwd=native.parent,
                                   env=env, stdout=output, stderr=subprocess.STDOUT, check=True)
                plan = case / "plan.json"
                plan.write_text(json.dumps(plan_for(item["model"]["tracks"])), encoding="utf-8")
                trace = case / "trace"
                with (case / "run.log").open("xb") as output:
                    subprocess.run([sys.executable, Path(__file__).with_name("compare.py"), plan,
                                    native, cs, trace, "--model", prepared], env=env,
                                   stdout=output, stderr=subprocess.STDOUT, check=True)
                frames = json.loads((trace / "comparison.json").read_text(encoding="utf-8"))["samples"]
                record.update(frames=len(frames), max_rgb=max(r["region_rgb_max"] for r in frames),
                              max_rgb_mae=max(r["region_rgb_mae"] for r in frames),
                              worst_over_16=max(r["region_pixels_over_16"] for r in frames),
                              max_missing=max(r["silhouette_missing_pixels"] for r in frames),
                              max_extra=max(r["silhouette_extra_pixels"] for r in frames),
                              max_alpha_mae=max(r["region_alpha_mae"] for r in frames),
                              state_mismatches=sum(bool(r["weight_differences"] or r["variable_differences"]
                                                        or r["action"][0] != r["action"][1]) for r in frames))
            except (OSError, ValueError, subprocess.CalledProcessError) as error:
                failures += 1
                record["error"] = str(error)
            print(json.dumps(record, ensure_ascii=False), file=log)
    if inputs["native"] != digest(native) or inputs["cs"] != digest(cs):
        raise RuntimeError("a probe binary changed during the run")
    return int(failures != 0)


if __name__ == "__main__":
    sys.exit(main())
