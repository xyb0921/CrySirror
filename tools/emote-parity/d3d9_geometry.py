"""Compare one native D3D9 capture with a CS canvas-space mesh snapshot."""
import argparse
import json
from pathlib import Path
import re
import subprocess

import numpy as np


def bounds(uv):
    return np.concatenate((uv.min(axis=0), uv.max(axis=0)))


def quad_affine_bound(native_uv, native_xy, cs_uv, cs_xy):
    """Bound the positional effect of triangulation when only one mesh is a quad."""
    if (len(native_uv) == 4) == (len(cs_uv) == 4):
        return None
    quad_uv, quad_xy = (native_uv, native_xy) if len(native_uv) == 4 else (cs_uv, cs_xy)
    lo, hi = quad_uv.min(axis=0), quad_uv.max(axis=0)
    if np.any(hi <= lo):
        return None
    indices = []
    for corner in (lo, [hi[0], lo[1]], [lo[0], hi[1]], hi):
        matches = np.flatnonzero(np.all(quad_uv == corner, axis=1))
        if len(matches) != 1:
            return None
        indices.append(matches[0])
    origin, right, bottom = quad_xy[indices[:3]]
    def residual(uv, xy):
        u, v = ((uv - lo) / (hi - lo)).T
        plane = origin + u[:, None] * (right - origin) + v[:, None] * (bottom - origin)
        return float(np.linalg.norm(xy - plane, axis=1).max())
    # Barycentric interpolation preserves affine maps. The sum bounds the
    # separation at any UV covered by both sets of triangles, including where
    # their diagonals cross. This says nothing about coverage or fragment colour.
    return residual(native_uv, native_xy) + residual(cs_uv, cs_xy)


def native_strips(lines, directory):
    groups = []
    for line in lines.splitlines():
        match = re.search(r'^(\d+) .*?PrimitiveType = D3DPT_TRIANGLESTRIP,.*?blob\("(.*?)"\).*?Stride = 24\)', line)
        if not match:
            continue
        call = int(match[1])
        vertices = np.fromfile(directory / match[2], dtype="<f4").reshape(-1, 6)
        extent = bounds(vertices[:, 4:])
        # The driver submits each mesh as successive strips with contiguous V ranges.
        if (groups and call == groups[-1]["last"] + 1
                and np.allclose(extent[[0, 2, 1]], groups[-1]["uv"][[0, 2, 3]], rtol=0, atol=1e-6)):
            group = groups[-1]
            group["last"] = call
            group["uv"][3] = extent[3]
            group["strips"].append(vertices)
        else:
            groups.append(dict(first=call, last=call, uv=extent, strips=[vertices]))
    return groups


def compare_geometry(apitrace, trace, cs_frame, output):
    dest = output.resolve()
    dest.mkdir()
    dump = [apitrace.resolve(), "dump", "--color=never"]
    path = trace.resolve()
    with (dest / "state.txt").open("wb") as f:
        subprocess.run([*dump, path], stdout=f, check=True)
    state = (dest / "state.txt").read_text(encoding="utf-8", errors="replace")
    with (dest / "draws.txt").open("wb") as f:
        subprocess.run([*dump, "--blobs", "--grep=DrawPrimitiveUP", path], cwd=dest, stdout=f, check=True)
    groups = native_strips((dest / "draws.txt").read_text(encoding="utf-8"), dest)
    frame = json.loads(cs_frame.read_bytes())
    if frame["size"] != [1280, 720] or not groups:
        raise ValueError("expected a logical 1280 x 720 CS frame and native D3D9 triangle strips")
    # The validated reference uses the centred D3D9 projection and its half-pixel
    # correction. Only its Z=0 model vertices map to logical (x+640, y+360).
    matrices = re.findall(r'SetVertexShaderConstantF\([^\n]*StartRegister = 0, pConstantData = \{([^}]+)\}, Vector4fCount = 4', state)
    expected = [0.5625, 0, 0, -0.28125, 0, -1, 0, 0.5, 0, 0, 1, 360, 0, 0, 1, 360]
    if not matrices or any(not np.allclose(np.fromstring(m, sep=","), expected) for m in matrices):
        raise ValueError("unsupported reference projection")
    parts = [(part, np.array(part["uvs"]), np.array(part["positions"])) for part in frame["parts"] if part["uvs"]]
    rows = []
    for group in groups:
        matches = [(part, uv, xy) for part, uv, xy in parts
                   if np.allclose(bounds(uv), group["uv"], rtol=0, atol=1e-6)]
        row = {"first_call": group["first"], "last_call": group["last"],
               "uv_bounds": group["uv"].tolist(), "candidate_count": len(matches)}
        rows.append(row)
        if len(matches) != 1:
            continue
        part, uv, xy = matches[0]
        row.update(part=part["id"], cs_texture=part["texture"], cs_masks=part["masks"], cs_blend=part["blend"])
        verts = np.vstack(group["strips"])
        native_vertices = np.unique(verts[:, [0, 1, 2, 4, 5]], axis=0)
        row["native_vertices"] = len(native_vertices)
        row["cs_vertices"] = len(uv)
        diffs = []
        cs_indices = set()
        # Do not interpolate to make the mesh grids coincide. Compare their actual shared UVs.
        for x, y, z, u, v in native_vertices:
            indices = np.flatnonzero(np.max(np.abs(uv - [u, v]), axis=1) < 1e-6)
            if z == 0 and len(indices) == 1:
                diffs.append(xy[indices[0]] - [float(x) + 640, float(y) + 360])
                cs_indices.add(indices[0])
        row["shared_vertices"] = len(diffs)
        row["full_vertex_match"] = len(diffs) == len(native_vertices) and len(cs_indices) == len(uv)
        if not row["full_vertex_match"] and (native_vertices[:, 2] == 0).all():
            bound = quad_affine_bound(native_vertices[:, 3:5].astype(float),
                                      native_vertices[:, :2].astype(float) + [640, 360], uv, xy)
            if bound is not None:
                row["quad_affine_bound_px"] = bound
        if diffs:
            row["median_delta_xy"] = np.median(diffs, axis=0).tolist()
            row["max_distance"] = float(np.linalg.norm(diffs, axis=1).max())
    if not any(row.get("shared_vertices") for row in rows):
        raise ValueError("no native vertices matched a unique CS atlas rectangle and UV")
    (dest / "geometry.json").write_text(json.dumps(rows, ensure_ascii=False, indent=2), encoding="utf-8")
    return rows


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("apitrace", type=Path)
    p.add_argument("trace", type=Path)
    p.add_argument("cs_frame", type=Path)
    p.add_argument("output", type=Path, help="new private directory for GPU buffers and report")
    args = p.parse_args()
    compare_geometry(args.apitrace, args.trace, args.cs_frame, args.output)


if __name__ == "__main__":
    main()
