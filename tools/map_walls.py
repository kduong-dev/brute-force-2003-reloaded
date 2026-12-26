#!/usr/bin/env python3
"""map_walls.py - puts a list of straight runs into a map file of Reloaded's editor, as invisible walls (#700).

usage:
  map_walls.py RUNS.json
      Checks the list and says what it holds; writes nothing.
  map_walls.py RUNS.json MAP.json OUT.json [--without KEY[=VALUE]]... [--replace | --add]
      Writes OUT.json: MAP.json with the runs as its `walls`, the rest of its text as it was, to the byte.

RUNS.json is a list of runs, or an object with one as its "runs". A run is an upright wall along a straight
line, in the map's metres (x east, z south, y up):
  {"from": [x, z], "to": [x, z], "foot": y, "height": h}
`foot` is the height of the floor it stands on. Any other member (a kind, a reason, a number) is only for
--without, which leaves out the runs whose KEY is true, or is VALUE: --without landing_edge, --without
kind=hall. It may be given more than once.

Each run becomes a wall, one longer than 50 m several of the same length, joined; runs joined at a corner have
the same point as their end and stay joined (the game's wall is 0.2 m thick and reaches 0.1 m past each end, so
nothing is open there). The walls are numbered after the map's highest number. A map that has walls already needs
--replace (its own go) or --add (they stay).

What the game wouldn't load is an error, all of them listed and nothing written: a member that is missing or no
number, ends under 0.1 m apart, a height not 1 to 20 m, more than 1024 walls in all. It also says how many ends
are free (at an opening, as they should be) and warns of ends that come within 0.5 m of another run's without
meeting it, and of walls low enough to jump. The file's format is in viewer/docs/editor.md, "Invisible walls".
"""
import argparse
import json
import math
import os
import re
import sys

# What a map file's wall may be (viewer/src/bin/play_editor_walls.rs FILE_LEAST, LENGTHS, HEIGHTS, MAX_WALLS).
SHORTEST, LONGEST = 0.1, 50.0
LOWEST, HIGHEST = 1.0, 20.0
MOST = 1024
# A wall lower than this is jumped from the floor it stands on (viewer/docs/editor.md, "Invisible walls").
JUMPED = 1.75
# Two runs' ends this near (m) that aren't one point are warned of: a character is about this wide.
NEAR = 0.5


def is_number(v):
    """Whether a JSON value is a finite number."""
    return isinstance(v, (int, float)) and not isinstance(v, bool) and math.isfinite(v)


def num(v):
    """A number to the millimetre as the game writes one: no ".0", no "-0"."""
    v = round(float(v), 3) + 0.0
    return str(int(v)) if v == int(v) else repr(v)


def read_runs(path):
    """The runs of a list file, as they are."""
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
    runs = data.get("runs") if isinstance(data, dict) else data
    if not isinstance(runs, list):
        sys.exit(f"{path}: not a list of runs, and no list as its \"runs\"")
    return runs


def left_out(run, rules):
    """Whether one of the --without rules (`KEY` or `KEY=VALUE`) names the run."""
    for rule in rules:
        key, equals, value = rule.partition("=")
        has = run.get(key)
        if (str(has) == value) if equals else (has is True):
            return True
    return False


def wrong(run):
    """Why the game wouldn't load a run, or None."""
    if not isinstance(run, dict):
        return "not a run"
    for key in ("from", "to"):
        point = run.get(key)
        if not (isinstance(point, list) and len(point) == 2 and all(map(is_number, point))):
            return f"its {key} isn't two numbers (x, z)"
    for key in ("foot", "height"):
        if not is_number(run.get(key)):
            return f"its {key} isn't a number"
    length = math.dist(run["from"], run["to"])
    if length < SHORTEST:
        return f"its ends are {length:.3f} m apart, under {SHORTEST}"
    if not LOWEST <= run["height"] <= HIGHEST:
        return f"its height {num(run['height'])} isn't {num(LOWEST)} to {num(HIGHEST)} m"
    return None


def walls_of(run):
    """The walls of a run, (from, to, foot, height): one, or as many of one length as keep to LONGEST."""
    a, b = run["from"], run["to"]
    # (the 2 mm: the game takes that much over, as its own files' ends are rounded to the millimetre)
    parts = max(1, math.ceil((math.dist(a, b) - 0.002) / LONGEST))
    at = [[round(a[i] + (b[i] - a[i]) * k / parts, 3) for i in (0, 1)] for k in range(parts + 1)]
    return [(at[k], at[k + 1], run["foot"], run["height"]) for k in range(parts)]


def report(walls):
    """Prints what the walls are, how their ends meet, and what is likely a slip."""
    lengths = [math.dist(a, b) for a, b, _, _ in walls]
    feet, heights = [w[2] for w in walls], [w[3] for w in walls]
    print(f"{len(walls)} walls, {sum(lengths):.0f} m in all: {min(lengths):.2f} to {max(lengths):.2f} m long, "
          f"{num(min(heights))} to {num(max(heights))} m high, feet at {num(min(feet))} to {num(max(feet))}")
    # (each end: its point, and the wall's own span of heights)
    ends = [(tuple(p), foot, foot + height, k) for k, (a, b, foot, height) in enumerate(walls) for p in (a, b)]
    near, free = [], 0
    for point, low, high, k in ends:
        others = [(math.dist(point, q), j) for q, l, h, j in ends if j != k and l < high and h > low]
        least = min(others, default=(math.inf, 0))
        if least[0] == 0.0:
            continue
        free += 1
        if least[0] < NEAR and k < least[1]:
            near.append((least[0], k, least[1], point))
    print(f"{len(ends) - free} of the {len(ends)} ends are on another wall's end, {free} are free (an opening is there)")
    for gap, k, j, point in sorted(near):
        print(f"  warning: walls {k + 1} and {j + 1} of these have ends {gap:.3f} m apart at {num(point[0])}, {num(point[1])}: one point joins them")
    low = sum(h < JUMPED for h in heights)
    if low:
        print(f"  warning: {low} walls are under {JUMPED} m high: a character jumps those")


def members(text):
    """The members of a JSON text's one object: (key, value, where its key starts, where its value ends)."""
    decode, space = json.JSONDecoder().raw_decode, re.compile(r"\s*")
    i = space.match(text, space.match(text).end() + 1).end()
    out = []
    while text[i] != "}":
        start = i
        key, i = decode(text, i)
        value, i = decode(text, space.match(text, space.match(text, i).end() + 1).end())
        out.append((key, value, start, i))
        i = space.match(text, i).end()
        if text[i] == ",":
            i = space.match(text, i + 1).end()
    return out


def entry(number, wall):
    """A wall's line in the file, as the game writes it."""
    (ax, az), (bx, bz), foot, height = wall
    return (f'{{ "id": {number}, "from": [{num(ax)}, {num(az)}], "to": [{num(bx)}, {num(bz)}], '
            f'"foot": {num(foot)}, "height": {num(height)} }}')


def put_in(text, walls, keep):
    """The map's text with the walls in it: in place of its `walls`, or after its lights (`keep`: after the
    walls it has). Exits with a message if it can't be."""
    data = json.loads(text)
    if not isinstance(data, dict) or data.get("format") != "bf_play map":
        sys.exit("the map isn't a file of the map editor's (no \"format\": \"bf_play map\")")
    parts = members(text)
    has = [v for v in data.get("walls", []) if keep]
    if len(has) + len(walls) > MOST:
        sys.exit(f"{len(has) + len(walls)} walls: a map takes {MOST}")
    ids = [e["id"] for key in ("placed", "lights", "walls") for e in data.get(key, []) if isinstance(e, dict) and is_number(e.get("id"))]
    first = max(ids, default=0) + 1
    lines = [json.dumps(v, ensure_ascii=False) for v in has] + [entry(first + k, w) for k, w in enumerate(walls)]
    section = '"walls": [\n    ' + ",\n    ".join(lines) + "\n  ]"
    spans = {key: (start, end) for key, _, start, end in parts}
    if "walls" in spans:
        start, end = spans["walls"]
        out = text[:start] + section + text[end:]
    else:
        end = next(spans[key][1] for key in ("lights", "placed", parts[-1][0]) if key in spans)
        out = text[:end] + ",\n  " + section + text[end:]
    # (what was written reads as the map with the walls and nothing else changed)
    again = json.loads(out)
    assert {k: v for k, v in again.items() if k != "walls"} == {k: v for k, v in data.items() if k != "walls"}
    assert len(again["walls"]) == len(lines)
    print(f"numbered {first} to {first + len(walls) - 1}" + (f", after the map's own {len(has)}" if has else ""))
    return out


def main():
    """Reads the list, checks it, says what it holds and writes the map."""
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("runs", metavar="RUNS.json")
    parser.add_argument("map", metavar="MAP.json", nargs="?")
    parser.add_argument("out", metavar="OUT.json", nargs="?")
    parser.add_argument("--without", metavar="KEY[=VALUE]", action="append", default=[], help="leave out the runs whose KEY is true, or is VALUE")
    had = parser.add_mutually_exclusive_group()
    had.add_argument("--replace", action="store_true", help="the map's own walls go")
    had.add_argument("--add", action="store_true", help="the map's own walls stay")
    args = parser.parse_args()
    if args.map and not args.out:
        parser.error("name the file to write (OUT.json)")

    runs = read_runs(args.runs)
    kept = [(n, r) for n, r in enumerate(runs, 1) if not (isinstance(r, dict) and left_out(r, args.without))]
    if len(kept) < len(runs):
        print(f"{len(runs)} runs, {len(runs) - len(kept)} left out ({', '.join(args.without)})")
    bad = [(n, r, why) for n, r in kept if (why := wrong(r))]
    for n, r, why in bad:
        number = f" (id {r['id']})" if isinstance(r, dict) and "id" in r else ""
        print(f"run {n}{number}: {why}")
    if bad:
        sys.exit(f"{len(bad)} of {len(kept)} runs can't be walls: nothing written")
    walls = [w for _, r in kept for w in walls_of(r)]
    if not walls:
        sys.exit("no runs: nothing written")
    if len(walls) > MOST:
        sys.exit(f"{len(walls)} walls: a map takes {MOST}")
    report(walls)
    if not args.map:
        return
    if any(os.path.exists(args.out) and os.path.samefile(args.out, p) for p in (args.runs, args.map)):
        sys.exit("OUT.json is a file that's read: name another")
    with open(args.map, encoding="utf-8", newline="") as f:
        text = f.read()
    try:
        data = json.loads(text)
    except ValueError as e:
        sys.exit(f"{args.map}: {e}")
    if isinstance(data, dict) and data.get("walls") and not (args.replace or args.add):
        sys.exit(f"the map has {len(data['walls'])} walls already: --replace drops them, --add keeps them")
    out = put_in(text, walls, args.add)
    with open(args.out, "w", encoding="utf-8", newline="") as f:
        f.write(out)
    print(f"wrote {args.out}")


if __name__ == "__main__":
    main()
