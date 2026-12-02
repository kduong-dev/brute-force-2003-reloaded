#!/usr/bin/env python3
"""capture_diff.py - check that two runs of the demo repeat (#240).

usage:
  capture_diff.py frames DIR_A DIR_B [--list] [--save DIR]
      Compares two BF_CAPTURE folders picture by picture, by name (frame_NNN.png of the map, and the
      front end's menu_NNN.png and brief_NNN.png). Prints a summary line (pictures compared, how many
      differ, the first that does, the largest and the mean of the per-picture mean differences, 0-255
      over the three channels). --list adds a line for each differing picture (its mean difference, the
      number of pixels that differ, their bounding box and the largest difference); --save writes each
      differing picture's difference, x8, to DIR/diff_<name>.png. Exit status 1 if any differs.
  capture_diff.py state LOG_A LOG_B [-v]
      Compares the `state` lines two runs print with BF_STATE_LOG=1, paired by the simulation's time (the
      `t=` field). Only the first line of each t is read: BF_STATE_ALL=1 prints a line for every frame,
      so the frames of a stretch where the simulation is held (the LOADING cover, a menu, a
      BF_CAPTURE_FREEZE) share a t and only the first of them is compared; use `frames` for those. For
      each field (rnd, ale, fx, lights, mats, meshes, vis and each entity group g<hash>, whose count, set,
      ids and rows hashes are separate fields) prints when it first differed and for how many lines, with
      the group's component names. Entity ids differ from run to run and nothing may depend on them, so a
      difference of two kinds is only the ids': a field named *.ids, and lights.order (bevy sorts the
      point lights by entity) on a line where the lights themselves are the same (lights.n and lights.set
      equal) and lights.ids differs. They're labelled "entity ids" and don't count; any other field is a
      difference to chase. -v prints every differing line. Exit status 1 if a field differs by anything
      but the ids.

The flags may stand anywhere among the arguments. Needs Pillow and numpy for `frames`. See
viewer/docs/testtools/captures.md.
"""
import argparse
import glob
import os
import re
import struct
import sys


def frames(dir_a, dir_b, listing, save):
    import numpy as np
    from PIL import Image

    def load(path):
        return np.asarray(Image.open(path).convert("RGB"), dtype=np.int16)

    def pictures(folder):
        return {os.path.basename(p): p for p in glob.glob(os.path.join(folder, "*.png"))}

    # every picture by name: frame_NNN (the map), menu_NNN and brief_NNN (the front end's and the briefing's)
    pa, pb = pictures(dir_a), pictures(dir_b)
    names = sorted(set(pa) | set(pb))
    if save:
        os.makedirs(save, exist_ok=True)
    differing, means = [], []
    for name in names:
        if name not in pa or name not in pb:
            print(f"{name}: only in {'the first' if name in pa else 'the second'} folder")
            differing.append(name)
            continue
        a, b = load(pa[name]), load(pb[name])
        if a.shape != b.shape:
            print(f"{name}: sizes differ, {a.shape} and {b.shape}")
            differing.append(name)
            continue
        d = np.abs(a - b)
        means.append(float(d.mean()))
        changed = d.sum(axis=2) > 0
        if not changed.any():
            continue
        differing.append(name)
        if listing:
            ys, xs = np.nonzero(changed)
            print(f"{name:14s}: mean {means[-1]:.4f}  px {int(changed.sum()):7d}  "
                  f"bbox x {xs.min()}-{xs.max()} y {ys.min()}-{ys.max()}  max {int(d.max())}")
        if save:
            Image.fromarray(np.clip(d * 8, 0, 255).astype(np.uint8)).save(os.path.join(save, "diff_" + name))
    first = differing[0] if differing else "-"
    print(f"{len(names)} pictures compared ({len(pa)} and {len(pb)}); {len(differing)} differ; first {first}; "
          f"max mean {max(means, default=0.0):.4f}; mean of means {sum(means) / max(len(means), 1):.4f}")
    return 1 if differing else 0


def read_state(path):
    """The `state` lines of a log by their t= field, each split into named fields. Only the first line
    of a t is kept (under BF_STATE_ALL=1 several share one while the simulation is held)."""
    lines, order, legend = {}, [], {}
    with open(path, errors="replace") as f:
        for line in f:
            if line.startswith("group "):
                m = re.match(r"group (g[0-9a-f]+) = (.*)", line.strip())
                if m:
                    legend[m.group(1)] = m.group(2)
                continue
            if not line.startswith("state "):
                continue
            fields = {}
            for part in line.split()[1:]:
                key, _, value = part.partition("=")
                if key == "f":
                    continue
                if re.fullmatch(r"g[0-9a-f]{8}", key):
                    names = ("n", "set", "ids", "rows")
                elif key == "lights":
                    names = ("n", "set", "order", "ids")
                elif key in ("ale", "fx", "mats", "vis"):
                    names = ("n", "hash")
                else:
                    fields[key] = value
                    continue
                for name, v in zip(names, value.split(":")):
                    fields[f"{key}.{name}"] = v
            t = fields.get("t")
            if t is not None and t not in lines:
                lines[t] = fields
                order.append(t)
    return lines, order, legend


def sim_time(bits):
    return struct.unpack("<f", struct.pack("<I", int(bits, 16)))[0]


def id_driven(key, line_a, line_b):
    """Whether a field's difference on one line is only the entity ids': a *.ids field, or lights.order
    (the point lights in the order bevy sorts them, by entity) when the lights themselves (lights.n,
    lights.set) are equal and lights.ids differs, the ids having moved them past each other."""
    if key.endswith(".ids"):
        return True
    if key == "lights.order":
        same_lights = all(line_a.get(k) == line_b.get(k) for k in ("lights.n", "lights.set"))
        return same_lights and line_a.get("lights.ids") != line_b.get("lights.ids")
    return False


def state(log_a, log_b, verbose):
    a, order_a, legend_a = read_state(log_a)
    b, order_b, legend_b = read_state(log_b)
    common = [t for t in order_a if t in b]
    print(f"lines: {len(order_a)} and {len(order_b)}, {len(common)} in common")
    # per field: the first line it differed on and how many, and the same for the lines where it
    # wasn't the entity ids' doing
    first, count, other, first_other = {}, {}, {}, {}
    for t in common:
        for key in sorted(set(a[t]) | set(b[t])):
            if key == "t" or a[t].get(key) == b[t].get(key):
                continue
            ids = id_driven(key, a[t], b[t])
            first.setdefault(key, t)
            count[key] = count.get(key, 0) + 1
            if not ids:
                first_other.setdefault(key, t)
                other[key] = other.get(key, 0) + 1
            if verbose:
                print(f"t={sim_time(t):.4f} {key}: {a[t].get(key)} and {b[t].get(key)}{'  (entity ids)' if ids else ''}")
    if not first:
        print("every state line is the same")
    for key in sorted(first, key=lambda k: (sim_time(first[k]), k)):
        group = key.split(".")[0]
        what = legend_a.get(group) or legend_b.get(group) or ""
        what = (what[:110] + "...") if len(what) > 110 else what
        if key not in other:
            note = "  (entity ids)" if key.endswith(".ids") else "  (entity ids: bevy sorts the lights by them)"
        elif other[key] < count[key]:
            note = (f"  ({count[key] - other[key]} of them entity ids alone; the first that isn't at "
                    f"t={sim_time(first_other[key]):.4f})")
        else:
            note = ""
        print(f"{key:18s} first at t={sim_time(first[key]):8.4f}, {count[key]:5d} of {len(common)} lines{note}  {what}")
    return 1 if other else 0


def main(argv):
    parser = argparse.ArgumentParser(prog="capture_diff.py", description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", metavar="{frames,state}")
    f = commands.add_parser("frames", help="compare two capture folders picture by picture")
    f.add_argument("dir_a")
    f.add_argument("dir_b")
    f.add_argument("--list", action="store_true", help="a line for each differing picture")
    f.add_argument("--save", metavar="DIR", help="write each differing picture's difference, x8, to DIR/diff_<name>.png")
    s = commands.add_parser("state", help="compare the BF_STATE_LOG lines of two runs")
    s.add_argument("log_a")
    s.add_argument("log_b")
    s.add_argument("-v", "--verbose", action="store_true", help="print every differing line")
    args = parser.parse_args(argv[1:])
    if args.command == "frames":
        return frames(args.dir_a, args.dir_b, args.list, args.save)
    if args.command == "state":
        return state(args.log_a, args.log_b, args.verbose)
    parser.print_help()
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
