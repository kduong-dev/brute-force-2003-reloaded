#!/usr/bin/env python3
"""speed_test.py - how many characters Reloaded holds at a playable frame rate (#897).

usage:
  speed_test.py run EXE OUT [options]
      Runs EXE (a bf_play.exe, copied into OUT first) once for each map, window size and number of
      characters, one after another: BF_TEST_CROWD's fight on the game's levels, then, with --stand, its
      standing crowd on a map file, for the drawing alone. BF_FRAME_PARTS logs each run's frames and ends
      it. No vsync, no frame cap, no sound heard, the window in the background, no settings, saves or maps
      of the player's touched. Prints the tables of `table` at the end.
        --counts 8,16,32,64,128    the fighting characters
        --maps sdm_e40,sdm_e34     the levels they fight on (a walk graph is needed): the largest of the
                                   deathmatch's, open, and the smallest of the squads', with rooms
        --sizes 1280x720,1920x1080 the windows, in the screen's own pixels
        --stand FILE:X:Z:YAW       a map file and where the watcher stands on it (a copy of FILE is used)
        --stand-counts 0,16,32,64,128  (0: the map alone)
        --options index            more of BF_TEST_CROWD's options, for every fight
        --seconds 30 --warm-up 20  how long a fight's frames are kept, and how long it goes on before (a standing
                                   crowd, which changes nothing, has `STILL`)
        --data DIR                 the game's data (else BF_DATA_DIR, else "Brute Force/data" in the repo)
        --again                    also the runs OUT has a result of (else those are left as they are)
  speed_test.py table OUT
      The tables of an earlier series, as Markdown, one for each map and window size: the frame times, where
      they go, what the crowd did; then where 60 and 30 frames a second are lost.
  speed_test.py compare EXE_A EXE_B OUT [--data DIR] [--map mp1] [--bots 7]
      The same bot match on an arena in two builds, turn about and twice each, by BF_FRAME_TIME_LOG, which
      older builds have too: the frame times side by side. For a build without BF_TEST_CROWD, a published
      one's say.

A run that crashes or hangs (it is stopped a minute and a half after it should have ended) is tried once
more, and the table says so. The load other programs put on the processor just before each run is in the
table: over a few per cent the numbers aren't worth much. See viewer/docs/testtools/speed-test.md.
"""
import argparse
import ctypes
import json
import os
import re
import shutil
import statistics
import subprocess
import sys
import time

# how long (s) a run may take to load its map on top of what it logs, before it is stopped
LOADING = 90
# how long (s) a standing crowd's frames are kept, and how long it stands before
STILL = (15, 5)
# what a run takes on top of its times (s): the start, the map's load, the look at the other programs' load. Only
# the series' announcement goes by it
STARTING = 15
# how long (s) each run of `compare` is, from its start to its stop
COMPARED = 45
# how often (s) the graphics card is asked what it does during a run (nvidia-smi, a program of its own)
CARD_EVERY = 5
# the main thread's time as the tables split it: a row's name and the log's columns it adds up
PARTS = [
    ("the pair table's sight tests", ["pair_table"]),
    ("the brains' senses", ["senses"]),
    ("routes", ["routes"]),
    ("goals", ["goals"]),
    ("animation", ["animation"]),
    ("shots", ["shots"]),
    ("movement and collision", ["movement"]),
    ("ragdolls", ["ragdolls"]),
    ("the characters' other steps", ["characters_rest"]),
    ("new bodies", ["new_bodies"]),
    ("the characters' cameras", ["cameras"]),
    ("guns", ["guns"]),
    ("effects", ["effects"]),
    ("sounds", ["sounds"]),
    ("HUD", ["hud"]),
    ("the game's other systems", ["update_rest", "others_rest"]),
    ("transforms, visibility, layout", ["post_rest"]),
]


def cpu_times():
    """The processor's (idle, all) time so far, all cores together (GetSystemTimes)."""
    idle, kernel, user = (ctypes.c_ulonglong() for _ in range(3))
    ctypes.windll.kernel32.GetSystemTimes(ctypes.byref(idle), ctypes.byref(kernel), ctypes.byref(user))
    # (the kernel's time has the idle time in it)
    return idle.value, kernel.value + user.value


def load(seconds):
    """The processor's load over the next `seconds`, per cent of all its cores."""
    a = cpu_times()
    time.sleep(seconds)
    b = cpu_times()
    whole = b[1] - a[1]
    return 100.0 * (1.0 - (b[0] - a[0]) / whole) if whole else 0.0


class Counters(ctypes.Structure):
    """PROCESS_MEMORY_COUNTERS (psapi.h)."""
    _fields_ = [("cb", ctypes.c_ulong), ("PageFaultCount", ctypes.c_ulong)] + [
        (n, ctypes.c_size_t) for n in ("PeakWorkingSetSize", "WorkingSetSize", "QuotaPeakPagedPoolUsage", "QuotaPagedPoolUsage",
                                       "QuotaPeakNonPagedPoolUsage", "QuotaNonPagedPoolUsage", "PagefileUsage", "PeakPagefileUsage")]


def peak_memory(process):
    """The most memory `process` has had committed so far, GB."""
    c = Counters()
    c.cb = ctypes.sizeof(c)
    query = ctypes.windll.psapi.GetProcessMemoryInfo
    query.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_ulong]
    return c.PeakPagefileUsage / 2**30 if query(int(process._handle), ctypes.byref(c), c.cb) else 0.0


def gpu_state():
    """The graphics card's clock (MHz), load (%) and memory in use (MB), by nvidia-smi; None without it."""
    try:
        out = subprocess.run(["nvidia-smi", "--query-gpu=clocks.gr,utilization.gpu,memory.used", "--format=csv,noheader,nounits"],
                             capture_output=True, text=True, timeout=10, creationflags=subprocess.CREATE_NO_WINDOW).stdout
        return tuple(float(v) for v in out.splitlines()[0].split(","))
    except (OSError, ValueError, IndexError, subprocess.TimeoutExpired):
        return None


def environment(data, out, **hooks):
    """The run's environment: this one without any hook that may be set in it, the runs' own folders, and `hooks`."""
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith("BF_")}
    for name in ("saves", "maps"):
        os.makedirs(os.path.join(out, name), exist_ok=True)
    env.update(BF_DATA_DIR=data, BF_SAVES_DIR=os.path.join(out, "saves"), BF_MAPS_DIR=os.path.join(out, "maps"),
               BF_MUTE="1", BF_BACKGROUND="1", BF_SETTINGS="none", BF_TEST_SETTINGS="vsync=false")
    env.update(hooks)
    return env


def run_once(exe, env, log, limit, watch=None):
    """Runs `exe` till it ends, or stops it after `limit` s; what it says goes to `log`. Its exit code (None when
    stopped) and the most memory it had; `watch` is called about every second with the seconds since the start."""
    with open(log, "w", encoding="utf-8") as f:
        p = subprocess.Popen([exe], cwd=os.path.dirname(exe), env=env, stdout=f, stderr=subprocess.STDOUT)
        start, memory = time.time(), 0.0
        while p.poll() is None and time.time() - start < limit:
            time.sleep(1.0)
            memory = max(memory, peak_memory(p))
            if watch:
                watch(time.time() - start)
        stopped = p.poll() is None
        if stopped:
            p.kill()
        p.wait()
    # (a release build has no console: what it said is in its own log, beside it)
    own = os.path.join(os.path.dirname(exe), "logs", "latest.log")
    if os.path.exists(own) and os.path.getmtime(own) >= start - 1:
        with open(own, encoding="utf-8", errors="replace") as a, open(log, "a", encoding="utf-8") as b:
            b.write(a.read())
    return (None if stopped else p.returncode), memory


def copied(exe, out, name):
    """`exe` copied into a folder of its own in `out`, where its logs go too."""
    folder = os.path.join(out, name)
    os.makedirs(folder, exist_ok=True)
    to = os.path.join(folder, "bf_play.exe")
    shutil.copy2(exe, to)
    return to


def measure(exe, out, data, name, hooks, size, seconds, warm_up, scale):
    """One run of the series: its log's summary with what this script saw of it, kept as OUT/<name>.json. `scale` is the
    screen's (BF_WINDOW_SIZE is in the window's own units)."""
    result = os.path.join(out, name + ".json")
    w, h = size
    tries = []
    for attempt in range(2):
        if os.path.exists(result):
            os.remove(result)
        busy = load(2.0)
        seen = []
        env = environment(data, out, BF_FRAME_PARTS=f"{result},{seconds},{warm_up}", BF_WINDOW_SIZE=f"{round(w / scale)}x{round(h / scale)}", **hooks)
        look = lambda t: seen.append((t, gpu_state() if len(seen) % CARD_EVERY == 0 else None))
        code, memory = run_once(exe, env, os.path.join(out, name + ".log"), warm_up + seconds + LOADING, look)
        if code == 0 and os.path.exists(result):
            with open(result, encoding="utf-8") as f:
                r = json.load(f)
            # (the card over the time the frames were kept: the run's last `seconds`)
            card = [g for t, g in seen if g and t > seen[-1][0] - seconds]
            r.update(name=name, build=os.path.basename(os.path.dirname(exe)), asked=f"{w}x{h}", other_load=round(busy, 1), memory_gb=round(memory, 2),
                     card=[round(statistics.median(v)) for v in zip(*card)] if card else None, failed=tries)
            with open(result, "w", encoding="utf-8") as f:
                json.dump(r, f, indent=1)
            return r
        tries.append("stopped: it hung" if code is None else f"exit code {code & 0xffffffff:#x}")
        print(f"  {name}: {tries[-1]}{', once more' if attempt == 0 else ''}", flush=True)
    r = dict(name=name, build=os.path.basename(os.path.dirname(exe)), asked=f"{w}x{h}", failed=tries)
    with open(result, "w", encoding="utf-8") as f:
        json.dump(r, f, indent=1)
    return r


def screen_scale():
    """The main screen's scale (1.5 for 150%): BF_WINDOW_SIZE is in the window's own units, the sizes asked for in the
    screen's pixels."""
    ctypes.windll.shcore.SetProcessDpiAwareness(2)
    return ctypes.windll.user32.GetDpiForSystem() / 96.0


def numbers(text):
    return [int(v) for v in text.split(",") if v.strip()]


def find_data(given):
    """The game's data folder: `given`, BF_DATA_DIR's or the repo's."""
    here = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "Brute Force", "data")
    data = given or os.environ.get("BF_DATA_DIR") or here
    if not os.path.isdir(data):
        sys.exit(f"no game data at {data}: give it with --data")
    return os.path.abspath(data)


def series(a):
    out, data = os.path.abspath(a.out), find_data(a.data)
    if "," in out:
        sys.exit(f"{out}: BF_FRAME_PARTS can't write into a folder with a comma in its path")
    os.makedirs(out, exist_ok=True)
    sizes = [tuple(int(v) for v in s.split("x")) for s in a.sizes.split(",")]
    options = "".join(f",{o}" for o in a.options.split(",") if o)
    label = "".join(f"-{re.sub(r'[^a-z0-9]', '', o)}" for o in a.options.split(",") if o)
    runs = [(f"{m}-{n}-{w}x{h}{label}", {"BF_MAP": m, "BF_TEST_CROWD": f"{n}{options}"}, (w, h), (a.seconds, a.warm_up))
            for m in a.maps.split(",") if m for w, h in sizes for n in numbers(a.counts)]
    if a.stand:
        file, x, z, yaw = a.stand.rsplit(":", 3)
        copy = os.path.join(out, "stand-map.json")
        shutil.copyfile(file, copy)
        runs += [(f"stand-{n}-{w}x{h}", {"BF_TEST_MAP_FILE": copy, "BF_TEST_CROWD": f"{n},stand={x}:{z}:{yaw}"}, (w, h), STILL)
                 for w, h in sizes for n in numbers(a.stand_counts)]
    exe = copied(a.exe, out, a.build)
    print(f"{len(runs)} runs: about {sum(sum(t) + STARTING for *_, t in runs) / 60:.0f} min", flush=True)
    began, scale = time.time(), a.scale or screen_scale()
    for i, (name, hooks, size, (seconds, warm_up)) in enumerate(runs):
        result = os.path.join(out, name + ".json")
        if os.path.exists(result) and not a.again:
            print(f"[{i + 1}/{len(runs)}] {name}: there already", flush=True)
            continue
        r = measure(exe, out, data, name, hooks, size, seconds, warm_up, scale)
        if "columns" not in r:
            continue
        frame = r["columns"]["frame"]
        got = f"{r['width']}x{r['height']}"
        print(f"[{i + 1}/{len(runs)}] {name}: {r['fps']:.0f} fps, median {frame['median']:.1f} ms, 99% {frame['p99']:.1f} ms"
              f"{'' if got == r['asked'] else f' (the window is {got}: use --scale)'}; other programs' load {r['other_load']:.0f}%", flush=True)
    print(f"done in {(time.time() - began) / 60:.0f} min\n")
    tables(out)


def results(out):
    """The results in `out`, by what was run (a level or the standing crowd, the window's size and the options), each by
    the number of characters."""
    groups = {}
    for name in sorted(os.listdir(out)):
        if not name.endswith(".json") or name == "stand-map.json":
            continue
        with open(os.path.join(out, name), encoding="utf-8") as f:
            r = json.load(f)
        said = re.fullmatch(r"(.+?)-(\d+)-(\d+x\d+)(.*)", r.get("name", ""))
        if said:
            what, count, size, options = said.groups()
            groups.setdefault((what == "stand", what, size, options), {})[int(count)] = r
    return {k: dict(sorted(v.items())) for k, v in sorted(groups.items(), key=lambda g: (g[0][0], g[0][1], int(g[0][2].split("x")[0]), g[0][3]))}


def table(head, rows):
    """A Markdown table."""
    print("| " + " | ".join(head) + " |")
    print("|---|" + "--:|" * (len(head) - 1))
    for r in rows:
        print("| " + " | ".join(r) + " |")
    print()


def lost(runs, limit, what):
    """The number of characters at which the frame's `what` (a column of the summary) goes over `limit` ms, on the
    straight line between the two runs on either side of it."""
    points = [(n, r["columns"]["frame"][what]) for n, r in runs.items()]
    for i, (n, ms) in enumerate(points):
        if ms > limit:
            if i == 0:
                return f"under {n}"
            m, before = points[i - 1]
            return f"{m + (n - m) * (limit - before) / (ms - before):.0f}"
    return f"over {points[-1][0]}"


def tables(out):
    groups = results(out)
    good = {k: {n: r for n, r in runs.items() if "columns" in r} for k, runs in groups.items()}
    good = {k: runs for k, runs in good.items() if runs}
    if not good:
        sys.exit("no results")
    limits = []
    for (stands, what, size, options), runs in good.items():
        rs = list(runs.values())
        r = rs[0]
        print(f"### {'Standing on ' + r['map'] if stands else what}, {size}{' (' + options.strip('-') + ')' if options else ''}\n")
        print(f"{r['build']} build {r['version']} (debug assertions {'on' if r['debug_assertions'] else 'off'}), {r['adapter']}, {r['present']}. Milliseconds a frame.\n")
        column = lambda c, kind: [f"{r['columns'][c][kind]:.1f}" for r in rs]
        mean = lambda cols: [f"{sum(r['columns'][c]['mean'] for c in cols):.2f}" for r in rs]
        did = lambda f: [f(r["activity"], r["seconds"]) for r in rs]
        held = lambda r: max(r["held_up_by"], key=r["held_up_by"].get)
        whose = {"main": "the main thread", "render": "the render thread", "gpu": "the GPU"}
        rows = [["**a frame, median**"] + column("frame", "median"), ["95% are under"] + column("frame", "p95"), ["99% are under"] + column("frame", "p99"),
                ["the worst"] + column("frame", "worst"), ["frames a second"] + [f"{r['fps']:.0f}" for r in rs],
                ["over 16.7 ms"] + [f"{100 * r['over_16_7_ms']:.0f}%" for r in rs], ["over 33.3 ms"] + [f"{100 * r['over_33_3_ms']:.0f}%" for r in rs],
                ["held up by"] + [f"{whose[held(r)]} {100 * r['held_up_by'][held(r)]:.0f}%" for r in rs],
                ["**the main thread**, mean"] + mean(["main"])]
        rows += [[name] + mean(cols) for name, cols in PARTS]
        rows += [["**the hand-over**, mean"] + mean(["extract"]), ["**the render thread**, mean"] + mean(["render_work"]), ["**the GPU**, mean"] + mean(["gpu"])]
        if not stands:
            rows += [["alive"] + did(lambda a, s: f"{a['alive']:.0f}"), ["moving"] + did(lambda a, s: f"{a['moving']:.0f}"),
                     ["with a target"] + did(lambda a, s: f"{a['with_a_target']:.0f}"), ["rounds a second"] + did(lambda a, s: f"{a['rounds'] / s:.0f}"),
                     ["hits a second"] + did(lambda a, s: f"{a['hits'] / s:.1f}"), ["deaths a minute"] + did(lambda a, s: f"{60 * a['deaths'] / s:.0f}"),
                     ["hostile pairs"] + did(lambda a, s: str(a["pairs"])), ["pair tests a second"] + did(lambda a, s: f"{a['pair_tests_a_second']:.0f}"),
                     ["within 20 / 40 / 80 m of the one watched"] + did(lambda a, s: " / ".join(f"{a['within_of_the_player'][d]:.0f}" for d in ("20_m", "40_m", "80_m"))),
                     ["the game's speed"] + did(lambda a, s: f"{100 * a['game_seconds'] / s:.0f}%")]
        rows += [["in the picture"] + did(lambda a, s: f"{a['in_view']:.0f}"), ["memory, GB"] + [f"{r['memory_gb']:.1f}" for r in rs],
                 ["the graphics card's clock, MHz"] + [str(r["card"][0]) if r["card"] else "-" for r in rs],
                 ["other programs' load before"] + [f"{r['other_load']:.0f}%" for r in rs]]
        if any(r["failed"] for r in rs):
            rows.append(["failed tries"] + ["; ".join(r["failed"]) or "-" for r in rs])
        table(["characters"] + [str(n) for n in runs], rows)
        limits.append([f"{what} {size}{options}"] + [lost(runs, ms, kind) for ms in (1e3 / 60, 1e3 / 30) for kind in ("median", "p95")])
    print("### Where 60 and 30 frames a second are lost\n")
    print("The number of characters at which the frame goes over 16.7 and 33.3 ms, between the two runs on either side of it.\n")
    table(["", "60: the median", "60: 95% of the frames", "30: the median", "30: 95% of the frames"], limits)
    for runs in groups.values():
        for r in runs.values():
            if "columns" not in r:
                print(f"{r['name']}: no result ({'; '.join(r['failed'])})")


def compare(a):
    """The same match in two builds, turn about, twice each: by BF_FRAME_TIME_LOG's lines, the frames after the first
    half of a run."""
    out, data = os.path.abspath(a.out), find_data(a.data)
    os.makedirs(out, exist_ok=True)
    bots = ";".join(f"random:{(k + 1) % 2}" for k in range(a.bots))
    exes = {label: copied(exe, out, "compare-" + label) for label, exe in (("a", a.exe_a), ("b", a.exe_b))}
    rows = []
    for label in "abab":
        busy = load(2.0)
        log = os.path.join(out, f"compare-{label}{sum(r[0] == label for r in rows) + 1}.log")
        env = environment(data, out, BF_MAP=a.map, BF_DEATHMATCH="1", BF_BOTS=bots, BF_FRAME_TIME_LOG="1", BF_WINDOW_SIZE="1280x720")
        # (it has no end of its own)
        run_once(exes[label], env, log, COMPARED)
        with open(log, encoding="utf-8", errors="replace") as f:
            frames = [(float(m), float(w)) for m, w in re.findall(r"frame \d+: main ([\d.]+) ms, whole ([\d.]+) ms", f.read())]
        kept = frames[len(frames) // 2:]
        if not kept:
            sys.exit(f"{label}: no frames in {log}")
        whole = sorted(w for _, w in kept)
        rows.append([label, str(len(kept)), f"{statistics.median(m for m, _ in kept):.2f}", f"{statistics.median(whole):.2f}",
                     f"{whole[int(len(whole) * 0.99)]:.2f}", f"{busy:.0f}%"])
    print(f"a: {a.exe_a}\nb: {a.exe_b}\n\nMilliseconds.\n")
    table(["build", "frames", "the main schedules, median", "a frame, median", "99% are under", "other programs' load before"], rows)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="what", required=True)
    r = sub.add_parser("run")
    r.add_argument("exe")
    r.add_argument("out")
    r.add_argument("--build", default="release", help="the build's name in the results")
    r.add_argument("--counts", default="8,16,32,64,128")
    r.add_argument("--maps", default="sdm_e40,sdm_e34")
    r.add_argument("--sizes", default="1280x720,1920x1080")
    r.add_argument("--stand")
    r.add_argument("--stand-counts", default="0,16,32,64,128")
    r.add_argument("--options", default="")
    r.add_argument("--seconds", type=float, default=30)
    r.add_argument("--warm-up", type=float, default=20)
    r.add_argument("--scale", type=float, help="the screen's scale, 1.5 for 150%% (else the main screen's)")
    r.add_argument("--data")
    r.add_argument("--again", action="store_true")
    t = sub.add_parser("table")
    t.add_argument("out")
    c = sub.add_parser("compare")
    c.add_argument("exe_a")
    c.add_argument("exe_b")
    c.add_argument("out")
    c.add_argument("--data")
    c.add_argument("--map", default="mp1")
    c.add_argument("--bots", type=int, default=7)
    a = p.parse_args()
    {"run": series, "table": lambda a: tables(a.out), "compare": compare}[a.what](a)


if __name__ == "__main__":
    main()
