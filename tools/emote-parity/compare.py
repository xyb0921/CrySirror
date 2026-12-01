"""Compare two fixed-clock traces in their original 1280 x 720 canvas."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess

import numpy as np
from PIL import Image


def trace(directory):
    rows = {}
    for line in (directory / "trace.jsonl").read_text(encoding="utf-8-sig").splitlines():
        row = json.loads(line)
        key = row["stage"], row["frame"]
        if key in rows:
            raise ValueError(f"duplicate sample {key} in {directory}")
        rows[key] = row
    return rows


def image_metrics(native, cs, box):
    def load(path):
        with Image.open(path) as img:
            if img.size != (1280, 720):
                raise ValueError(f"unexpected canvas {img.size} in {path}")
            return np.array(img.convert("RGBA"), dtype=np.int16)

    a, b = load(native), load(cs)
    x, y, right, bottom = box
    src, dst = a[..., 3] >= 128, b[..., 3] >= 128
    reference = a[y:bottom, x:right]
    error = np.abs(reference - b[y:bottom, x:right])
    peak_rgb_error = error[..., :3].max(axis=2)
    edges = (reference[..., 3] > 0) & (reference[..., 3] < 255)
    return {
        "silhouette_missing_pixels": int((src & ~dst).sum()),
        "silhouette_extra_pixels": int((dst & ~src).sum()),
        "region_rgb_mae": float(error[..., :3].mean()),
        "region_rgb_max": int(peak_rgb_error.max()),
        "region_pixels_over_16": int((peak_rgb_error > 16).sum()),
        "region_alpha_mae": float(error[..., 3].mean()),
        "region_partial_alpha_pixels": int(edges.sum()),
        "region_partial_alpha_rgb_mae": float(error[edges, :3].mean()) if edges.any() else None,
    }


def trace_clock(plan):
    """Elapsed milliseconds at an absolute update index, including tick zero."""
    tick_ms = plan.get("tick_ms")
    times = plan.get("update_times_ms")
    if times is not None:
        count = 1 + sum(step["frames"] for step in plan["steps"])
        if (tick_ms is not None or not isinstance(times, list) or len(times) != count
                or not times or times[0] != 0 or any(type(t) is not int for t in times)
                or any(not 0 <= b - a <= 2**31 - 1 for a, b in zip(times, times[1:]))):
            raise ValueError("update_times_ms must start at zero and supply one monotone "
                             "integer timestamp per update, without tick_ms")
        return times.__getitem__
    if tick_ms is None:
        return lambda tick: tick * 1000 // 60
    if type(tick_ms) is not int or not 1 <= tick_ms <= 65535:
        raise ValueError("tick_ms must be a positive 16-bit integer")
    return lambda tick: tick * tick_ms


def compare(plan, native, cs, box):
    reference, actual = trace(native), trace(cs)
    x, y, right, bottom = box
    if not (0 <= x < right <= 1280 and 0 <= y < bottom <= 720):
        raise ValueError("region must be a nonempty rectangle inside the canvas")
    results = []
    expected = set()
    ticks = 0
    time_ms = trace_clock(plan)
    for stage, step in enumerate(plan["steps"]):
        frames = step["frames"]
        samples, images = set(step["samples"]), set(step.get("images", []))
        if frames < 0 or any(f < 0 or f > frames for f in samples) or not images <= samples:
            raise ValueError(f"invalid samples in stage {stage}")
        for f in sorted(samples):
            key = stage, f
            expected.add(key)
            a, b = reference[key], actual[key]
            ms = time_ms(ticks + f)
            if ms != a["elapsed_ms"] or ms != b["elapsed_ms"]:
                raise ValueError(f"clock mismatch at {key}")
            if not a["values"].keys() <= b["values"].keys():
                raise ValueError(f"missing native variable at {key}")
            row = {"stage": stage, "frame": f, "elapsed_ms": ms,
                   "action": [a["action"], b["action"]],
                   "variable_differences": {n: [v, b["values"][n]] for n, v in a["values"].items()
                                            if abs(v - b["values"][n]) > 1e-5}}
            if "weights" in a and "weights" in b:
                names = a["weights"].keys() | b["weights"].keys()
                row["weight_differences"] = {
                    n: [a["weights"].get(n), b["weights"].get(n)] for n in sorted(names)
                    if n not in a["weights"] or n not in b["weights"]
                    or abs(a["weights"][n] - b["weights"][n]) > 1e-5}
            if plan.get("read_variables"):
                requested = plan["read_variables"]
                if any(n not in a.get("requested", {}) for n in requested):
                    raise ValueError(f"native probe did not record every requested output at {key}")
                row["evaluated_outputs"] = {
                    n: [a["requested"][n], b["evaluated"].get(n)] for n in requested}
            if f in images:
                name = f"{stage}-{f}.png"
                row.update(image_metrics(native / name, cs / name, box))
                mesh = cs / f"{stage}-{f}.json"
                if not mesh.is_file():
                    raise ValueError(f"missing CS mesh capture {mesh}")
            results.append(row)
        ticks += frames
    if reference.keys() != expected or actual.keys() != expected:
        raise ValueError("unexpected trace samples")
    return {"canvas": [1280, 720], "region_xyxy": box, "samples": results}


def digest(path):
    sha = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1024 * 1024), b""):
            sha.update(block)
    return sha.hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("plan", type=Path)
    parser.add_argument("native", type=Path, help="native trace directory, or NativeTrace.exe with --model")
    parser.add_argument("cs", type=Path, help="CS trace directory, or emote_trace with --model")
    parser.add_argument("output", type=Path, help="new directory for the report and optional traces")
    parser.add_argument("--model", type=Path, help="capture both traces with the same prepared PSB")
    parser.add_argument("--region", type=int, nargs=4, default=[0, 0, 1280, 720])
    args = parser.parse_args()
    plan, native, cs, dst = (p.resolve() for p in (args.plan, args.native, args.cs, args.output))
    dst.mkdir()
    record = {"plan_sha256": digest(plan)}
    if args.model:
        model = args.model.resolve()
        record["model_sha256"] = digest(model)
        for name, exe in (("native", native), ("cs", cs)):
            env = os.environ.copy()
            if name == "native":
                env["PATH"] = os.pathsep.join([str(exe.parent / "lib"), str(exe.parent / "lib/x64"), env["PATH"]])
            record[name + "_exe_sha256"] = digest(exe)
            with (dst / (name + ".log")).open("wb") as log:
                subprocess.run([exe, model, plan, dst / name], cwd=exe.parent,
                               env=env, stdout=log, stderr=subprocess.STDOUT, check=True)
        if record["model_sha256"] != digest(model) or record["plan_sha256"] != digest(plan):
            raise ValueError("inputs changed during capture")
        native, cs = dst / "native", dst / "cs"
    report = compare(json.loads(plan.read_text(encoding="utf-8-sig")), native, cs, args.region)
    (dst / "comparison.json").write_text(json.dumps({**record, **report}, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
