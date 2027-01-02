#!/usr/bin/env python3
"""heavy.py - starts a heavy run (a build, a test suite, a simulation, a game run) with a limit on its threads,
and in line with the others, so that they share the PC and it stays usable.

usage:
  heavy.py [--slot N] [--threads N] [--kind build|test|sim|game] [--timeout SECONDS] -- COMMAND ...
      Runs COMMAND below normal priority on a few of the PC's threads (LIMITS, below), and waits in line first
      if the PC is taken. Its output and exit code come through as they are; only a run that has to wait says
      so, on stderr. Stopping this script stops COMMAND and all it started, and what COMMAND leaves running
      when it ends is stopped too.
        --slot      builds in slot N (D:/cargo-target/bf_slotN), with the environment CLAUDE.md gives for it, and
                    takes the slot for this worktree. Refused (exit code 3) where another worktree has it
        --threads   another number of threads than its kind has
        --kind      what it is. Without it: what the command says (cargo build or run, cargo test, or a program
                    whose name begins with bf_play or another of GAMES), or sim. So a copy of the game under
                    another name needs --kind game
        --timeout   stops it after that many seconds (exit code 124). Waiting in line doesn't count
      From viewer/, as cargo needs it:  python ../tools/heavy.py --slot 1 -- cargo build --bins
      The environment goes in front:    BF_MAP=e34 python tools/heavy.py -- bf_play.exe
      A script's own runs go through it one by one: they wait for each other. Inside another's run it just runs
      COMMAND: the outer one's place and limits hold.
  heavy.py status
      What runs, for whom, since when and on how many threads, what waits and why, and who has the slots.
  heavy.py take N [WORKTREE]
  heavy.py free N
      Gives slot N to this worktree (or the one named), or to nobody.
  heavy.py recording on|off [--pid PID]
      For the xemu agent: while xemu records, one build goes at a time. The flag ends with that xemu.

Windows only. The limits for every worktree at once: limits.json in D:/cargo-target/heavy, e.g. {"sim": 4}.
"""
import argparse
import contextlib
import ctypes
import functools
import json
import msvcrt
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time
from collections import Counter
from ctypes import wintypes
from pathlib import Path

# The threads a run of each kind gets, how many games go at once, and the threads left to the person at the PC. The
# builds', tests', simulations' and games' numbers are those the lead set by hand before (#1071); a game's two threads
# come from a capture of e34, which uses 0.6 on average and 1.4 at most. limits.json in SHARED changes any of them for
# every worktree, from the next run on
LIMITS = {"build": 4, "test": 8, "sim": 8, "game": 2, "games at once": 3, "free": 4}
KINDS = ("build", "test", "sim", "game")
# How the names of the project's programs begin, also those of the copies agents keep (bf_play_old.exe), and the
# game's own in a release (tools/package.ps1): a run of one counts as a game
GAMES = ("bf_play", "bf_level", "bf_viewer", "glb_viewer", "bruteforcereloaded")
# What the launchers of all worktrees share, in a folder beside the build slots (CLAUDE.md, "Building and running"):
# run-<pid>.json for each run, recording-<pid>.json for each xemu that records, limits.json, and slot<N>.txt with
# the path of the worktree that has slot N (it may be written by hand), and for how long. BF_HEAVY_DIR names another
# folder, for a test that must not get in the real line
SHARED = Path(os.environ.get("BF_HEAVY_DIR") or "D:/cargo-target/heavy")
if not SHARED.parent.is_dir():
    SHARED = Path(tempfile.gettempdir()) / "bf-heavy"
# A run that doesn't fit yet lets smaller ones pass it for this long (s), then nobody
PATIENCE = 600
# set in a run's environment: a heavy.py inside another's run has its place already
INSIDE = "BF_HEAVY_RUN"
# the first port of the runs' own sccache servers (environment); sccache's usual one is 4226
CACHE_PORT = 4300

_DLL = ctypes.WinDLL("kernel32", use_last_error=True)
_H, _D, _B, _P = wintypes.HANDLE, wintypes.DWORD, wintypes.BOOL, ctypes.c_void_p


def _kernel(name, result, *arguments):
    """A kernel32 function with its types."""
    f = getattr(_DLL, name)
    f.restype, f.argtypes = result, arguments
    return f


OpenProcess = _kernel("OpenProcess", _H, _D, _B, _D)
CloseHandle = _kernel("CloseHandle", _B, _H)
GetProcessTimes = _kernel("GetProcessTimes", _B, _H, _P, _P, _P, _P)
WaitForSingleObject = _kernel("WaitForSingleObject", _D, _H, _D)
GetCurrentProcess = _kernel("GetCurrentProcess", _H)
CreateJobObject = _kernel("CreateJobObjectW", _H, _P, wintypes.LPCWSTR)
OpenJobObject = _kernel("OpenJobObjectW", _H, _D, _B, wintypes.LPCWSTR)
SetInformationJobObject = _kernel("SetInformationJobObject", _B, _H, ctypes.c_int, _P, _D)
QueryInformationJobObject = _kernel("QueryInformationJobObject", _B, _H, ctypes.c_int, _P, _D, _P)
AssignProcessToJobObject = _kernel("AssignProcessToJobObject", _B, _H, _H)
GetLogicalProcessorInformationEx = _kernel("GetLogicalProcessorInformationEx", _B, ctypes.c_int, _P, _P)


def checked(ok):
    """Raises Windows' own error for a call that failed."""
    if not ok:
        raise ctypes.WinError(ctypes.get_last_error())
    return ok


def cores():
    """The processor's cores as (speed class, [its threads]): a hybrid one has fast cores with two threads each
    and slow ones with one, which come in a lower class."""
    size = wintypes.DWORD()
    GetLogicalProcessorInformationEx(0, None, ctypes.byref(size))  # 0: one record for each core
    records = ctypes.create_string_buffer(size.value)
    checked(GetLogicalProcessorInformationEx(0, records, ctypes.byref(size)))
    found, at = [], 0
    while at < size.value:
        length, = struct.unpack_from("<I", records, at + 4)
        speed, threads = records.raw[at + 9], struct.unpack_from("<Q", records, at + 32)[0]
        found.append((speed, [t for t in range(64) if threads >> t & 1]))
        at += length
    return found


def shared_threads(found, free):
    """The threads the heavy runs share, in the order they are given out. `free` of them (or a few more: whole
    cores) stay out of it for the person at the PC, from the fastest cores. A run's threads are on cores of their
    own as long as there are any, the fast ones first: two threads of one core do little more than one."""
    left = []
    for _, threads in sorted(found, key=lambda c: (-c[0], -c[1][0])):
        if len(left) < free:
            left += threads
    order = sorted((n, -speed, t) for speed, threads in found for n, t in enumerate(threads) if t not in left)
    return [t for _, _, t in order]


def born(pid):
    """When a process started, in Windows' count, or None if it has ended. Windows uses a pid again, so the two
    together name a process."""
    process = OpenProcess(0x100000 | 0x1000, False, pid)  # SYNCHRONIZE, PROCESS_QUERY_LIMITED_INFORMATION
    if not process:
        return None
    try:
        times = (ctypes.c_uint64 * 4)()
        if not GetProcessTimes(process, *(ctypes.byref(times, 8 * i) for i in range(4))):
            return None
        return None if WaitForSingleObject(process, 0) == 0 else times[0]
    finally:
        CloseHandle(process)


@contextlib.contextmanager
def locked():
    """Holds SHARED for this process. Windows lets go of the lock if the process dies."""
    SHARED.mkdir(parents=True, exist_ok=True)
    with open(SHARED / "lock", "a+b") as f:
        end = time.monotonic() + 60
        while True:
            try:
                f.seek(0)
                msvcrt.locking(f.fileno(), msvcrt.LK_NBLCK, 1)
                break
            except OSError:
                if time.monotonic() > end:
                    sys.exit(f"heavy: another process has held {SHARED / 'lock'} for a minute")
                time.sleep(0.05)
        try:
            yield
        finally:
            f.seek(0)
            msvcrt.locking(f.fileno(), msvcrt.LK_UNLCK, 1)


def living(kind):
    """The files `<kind>-<pid>.json` of SHARED whose process still runs; the others are removed. That is how a run
    that crashed or was killed gives its place back."""
    found = []
    for f in SHARED.glob(f"{kind}-*.json"):
        try:
            entry = json.loads(f.read_text("utf-8"))
            if entry["born"] == born(entry["pid"]):
                found.append(entry)
                continue
        except (OSError, ValueError, KeyError, TypeError):
            pass
        with contextlib.suppress(OSError):
            f.unlink()
    return sorted(found, key=lambda e: (e["since"], e["pid"]))


def save(kind, entry):
    """Writes the file `living` reads."""
    (SHARED / f"{kind}-{entry['pid']}.json").write_text(json.dumps(entry), "utf-8")


def limits():
    """LIMITS with what limits.json changes."""
    try:
        changes = json.loads((SHARED / "limits.json").read_text("utf-8-sig"))
        wrong = [k for k, v in changes.items() if k not in LIMITS or type(v) is not int or v < 0]
    except FileNotFoundError:
        return LIMITS
    except (OSError, ValueError, AttributeError) as e:
        changes, wrong = {}, [e]
    if wrong:
        say_once(f"heavy: left out of {SHARED / 'limits.json'}: {', '.join(map(str, wrong))}")
    return LIMITS | {k: v for k, v in changes.items() if k not in wrong}


@functools.cache
def say_once(text):
    """Prints a text on stderr the first time it is given (a run in line reads the limits every second)."""
    print(text, file=sys.stderr, flush=True)


def plan(runs, spare, most, recording, now):
    """Why each run in line has to wait, by its pid, or None for one that may start now. `runs` are all the runs in
    the order they came, `spare` the number of threads nobody has, `most` how many games go at once.

    The line goes in order. But a run that waits for one of its own kind to end is passed by other kinds, and one
    that waits for threads is passed by those that fit, until it has waited PATIENCE: so a big run gets its turn."""
    kinds = Counter(r["kind"] for r in runs if r["started"])
    why, first = {}, None
    for r in runs:
        if r["started"]:
            continue
        if r["kind"] == "game" and kinds["game"] >= most:
            reason = f"{kinds['game']} games run, {most} at most"
        elif recording and r["kind"] in ("build", "test") and kinds["build"] + kinds["test"]:
            reason = "xemu records: one build at a time"
        elif first:
            reason = f"{first['who']} has waited longest"
        elif r["threads"] > spare:
            reason = f"needs {r['threads']} threads, {spare} free"
            if now - r["since"] > PATIENCE:
                first = r
        else:
            reason = None
            spare -= r["threads"]
            kinds[r["kind"]] += 1
        why[r["pid"]] = reason
    return why


def outlook():
    """The runs, the threads they share, those nobody has, and `plan` for the runs in line. Call it `locked`."""
    now, limit, runs = time.time(), limits(), living("run")
    shared = shared_threads(cores(), limit["free"])
    taken = {t for r in runs for t in r["cpus"]}
    spare = [t for t in shared if t not in taken]
    # a number of threads that was fine when the run came may be more than there are now
    for r in runs:
        if not r["started"]:
            r["threads"] = max(1, min(r["threads"], len(shared)))
    return runs, shared, spare, plan(runs, len(spare), limit["games at once"], living("recording"), now)


def stand_in_line(run):
    """Waits until `run` may start and gives it its threads."""
    said = None
    while True:
        with locked():
            save("run", run)
            runs, _, spare, why = outlook()
            reason = why[run["pid"]]
            if reason is None:
                mine = next(r for r in runs if r["pid"] == run["pid"])
                run["cpus"], run["started"] = spare[:mine["threads"]], time.time()
                save("run", run)
                break
        if not said:
            said = reason
            print(f"heavy: waiting in line: {reason} (python tools/heavy.py status shows the line)", file=sys.stderr,
                  flush=True)
        time.sleep(1)
    if said:
        print(f"heavy: started after {span(time.time() - run['since'])}", file=sys.stderr, flush=True)


def job_name(run):
    """The name of a run's job object, by which `processor_time` finds it."""
    return f"bf-heavy-{run['pid']}-{run['born']}"


def confine(run=None):
    """Keeps this process, and every one it starts from now on, on the run's threads and below normal priority.
    Windows ends those that are left when this process ends, whatever ends it: the job's only handle goes with it.
    Without a run it does only that (branches.py).

    The job holds the priority itself: an inherited one is lowered once more, to idle, by a script's own `nice`."""
    # JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, _AFFINITY and _PRIORITY_CLASS; BELOW_NORMAL_PRIORITY_CLASS
    flags, below_normal = 0x2000 | (0x10 | 0x20 if run else 0), 0x4000 if run else 0
    threads = sum(1 << t for t in run["cpus"]) if run else 0
    # JOBOBJECT_EXTENDED_LIMIT_INFORMATION: the basic limits, then counters and memory limits we leave out
    limit = struct.pack("<qqI4xQQI4xQII", 0, 0, flags, 0, 0, 0, threads, below_normal, 0) + bytes(80)
    job = checked(CreateJobObject(None, job_name(run) if run else None))
    checked(SetInformationJobObject(job, 9, limit, len(limit)))
    checked(AssignProcessToJobObject(job, GetCurrentProcess()))


def processor_time(run):
    """The processor time (s) the run's processes have used, or None if it is over."""
    job = OpenJobObject(0x4, False, job_name(run))  # JOB_OBJECT_QUERY
    if not job:
        return None
    try:
        times = (ctypes.c_uint64 * 6)()  # JOBOBJECT_BASIC_ACCOUNTING_INFORMATION: user, kernel, then others
        return (times[0] + times[1]) / 1e7 if QueryInformationJobObject(job, 1, times, 48, None) else None
    finally:
        CloseHandle(job)


def kind_of(command):
    """What a command is by its own words: "build", "test" or "game", or None where they don't say, or where it is
    light (`cargo --version`, `cargo tree`). The reminder hook asks it too (.claude/hooks/remind_heavy.py)."""
    name = command[0].replace("\\", "/").split("/")[-1].lower().removesuffix(".exe")
    if name != "cargo":
        return "game" if name.startswith(GAMES) else None
    words = command[1:command.index("--")] if "--" in command else command[1:]
    # what cargo is to do comes after a +toolchain and its own options, four of which take a word
    while words and words[0].startswith(("-", "+")):
        words = words[2 if words[0] in ("-C", "-Z", "--config", "--color") else 1:]
    if not words or "-h" in words or "--help" in words:
        return None
    # `cargo run` counts as a build, also where the game comes after it: what it builds first is the heavier part
    return {"test": "test", "t": "test", "bench": "test"}.get(words[0]) or (
        "build" if words[0] in ("build", "b", "check", "c", "clippy", "rustc", "doc", "fix", "run", "r") else None)


def here():
    """This folder's worktree, its branch and the main checkout; a None for each, outside a repository."""
    with contextlib.suppress(OSError):
        out = subprocess.run(["git", "rev-parse", "--path-format=absolute", "--show-toplevel", "--git-common-dir",
                              "--abbrev-ref", "HEAD"], capture_output=True, text=True, encoding="utf-8").stdout
        lines = out.splitlines()
        if len(lines) == 3:
            return Path(lines[0]), lines[2], Path(lines[1]).parent
    return None, None, None


def slot_folder(n):
    """Build slot n's folder, or the program stops: there is none."""
    folder = SHARED.parent / f"bf_slot{n}"
    if not folder.is_dir():
        sys.exit(f"heavy: no build slot {n} ({folder})")
    return folder


def slot_owner(n):
    """The worktree that has slot n, or None: nobody has it, that worktree is gone, or it had the slot only until a
    process ended, and that has. The guard of the branch rules asks it too (.claude/hooks/guard_branches.py). (A file
    written by hand in PowerShell may be UTF-16.)"""
    try:
        data = (SHARED / f"slot{n}.txt").read_bytes()
    except OSError:
        return None
    text = data.decode("utf-16" if data[:2] in (b"\xff\xfe", b"\xfe\xff") else "utf-8-sig", "replace").strip()
    owner = Path(text.splitlines()[0].strip().strip('"')) if text else None
    until = re.search(r"^until process (\d+) \((\d+)\) ends", text, re.M)  # its pid, and when it started
    if until and born(int(until[1])) != int(until[2]):
        return None
    return owner if owner and owner.is_dir() else None


def take_slot(n, tree, by=None):
    """Gives slot n to the worktree `tree`, or to nobody (None). With `by`, the pid of a process, only until that one
    ends, whatever ends it. Call it `locked`."""
    owner, file = slot_owner(n), SHARED / f"slot{n}.txt"
    if not (tree and owner and owner.samefile(tree)):
        # `freshen` goes by the mark of who built there last, and a build without this script leaves none
        built_by(n).unlink(missing_ok=True)
    if tree:
        until = f"until process {by} ({born(by)}) ends\n" if by else ""
        file.write_text(f"{tree.as_posix()}\n{until}", "utf-8")
    else:
        file.unlink(missing_ok=True)


def built_by(n):
    """The file in slot n's folder with the worktree that built there last, since the slot last changed hands."""
    return slot_folder(n) / "built-by.txt"


def environment(run, main):
    """The environment of the run's command: its limits in the words cargo and the test programs know, and the
    slot's (CLAUDE.md, "Building and running"). What is set already stays, but for the slot's folder."""
    env = dict(os.environ)
    if run["cpus"]:
        env[INSIDE] = str(run["pid"])
        # cargo and the tests count all of the PC's threads, whatever they may use. A test run builds first
        jobs = run["threads"] if run["kind"] == "build" else min(run["threads"], limits()["build"])
        env.setdefault("CARGO_BUILD_JOBS", str(jobs))
        env.setdefault("RUST_TEST_THREADS", str(len(run["cpus"])))
        # sccache has its server run the compilers, and that is no child of ours: one that runs already would compile
        # past the limit, one that this run starts would end with it, under other builds too. So each run has a server
        # of its own, which its first compiler starts. The port goes with its first thread, which no other run has; the
        # cache on the disk is everybody's
        env.setdefault("SCCACHE_SERVER_PORT", str(CACHE_PORT + run["cpus"][0]))
    if run["slot"]:
        env["CARGO_TARGET_DIR"] = slot_folder(run["slot"]).as_posix()
        env["CARGO_INCREMENTAL"] = "0"
        if main:
            env.setdefault("BF_DATA_DIR", (main / "Brute Force/data").as_posix())
    return env


def freshen(slot, tree):
    """A slot that another tree built in last can hand back that tree's library, and its build script's output, as
    this one's (CLAUDE.md, "Building and running"; #1058). Their sources count as changed then."""
    mark = built_by(slot)
    with contextlib.suppress(OSError):
        if mark.read_text("utf-8") == tree.as_posix():
            return
    for name in ("viewer/src/lib.rs", "viewer/build.rs"):
        if (tree / name).is_file():
            os.utime(tree / name)
    mark.write_text(tree.as_posix(), "utf-8")


def call(command, env, timeout):
    """Runs the command with this process's own input and output, and returns its exit code."""
    # Windows would look in its own folder first and find WSL's bash, or its own `timeout`: as a shell does, by PATH
    program = shutil.which(command[0], path=env.get("PATH"))
    try:
        if not program:
            raise FileNotFoundError("no such program")
        child = subprocess.Popen([program, *command[1:]], env=env, stdin=stream(0), stdout=stream(1), stderr=stream(2))
    except OSError as e:
        print(f"heavy: can't start {command[0]}: {e}. NAME=value goes in front of python, a script after its program "
              "(bash run.sh), a line with && or | in bash -c \"...\"", file=sys.stderr)
        return 127
    try:
        return child.wait(timeout)
    except subprocess.TimeoutExpired:
        print(f"heavy: stopped after {span(timeout)} (--timeout)", file=sys.stderr)
        return 124
    except KeyboardInterrupt:
        # Ctrl+C reached the command too: it has a moment for its own way out
        with contextlib.suppress(subprocess.TimeoutExpired):
            return child.wait(10)
        return 130


def stream(number):
    """Standard input (0), output (1) or error (2), handed on by name: a program without a console (the release
    exe) gets none of them otherwise. None where this process has none."""
    try:
        os.fstat(number)
        return number
    except OSError:
        return None


def start(a):
    """Runs a command in its place and returns its exit code."""
    tree, branch, main = here()
    kind = a.kind or kind_of(a.command) or "sim"
    # a slot named in the environment is one as well
    named = re.search(r"[\\/]bf_slot(\d)[\\/]?$", os.environ.get("CARGO_TARGET_DIR", ""))
    slot = a.slot or (int(named[1]) if named else None)
    who = Path.cwd().as_posix() if not tree else tree.name if branch == "HEAD" else f"{branch} ({tree.name})"
    run = {"pid": os.getpid(), "born": born(os.getpid()), "since": time.time(), "started": None, "cpus": [],
           "kind": kind, "threads": max(1, a.threads or limits()[kind]), "slot": slot, "who": who,
           "command": subprocess.list2cmdline(a.command)}
    if slot:
        slot_folder(slot)
        with locked():
            owner = slot_owner(slot)
            if owner and not (tree and owner.samefile(tree)):
                print(f"heavy: slot {slot} is taken by another worktree, {owner}. Build in your own slot. If the lead "
                      f"gave you this one, take it first: python tools/heavy.py take {slot}", file=sys.stderr)
                return 3
            if tree and not owner:
                take_slot(slot, tree)
    if not os.environ.get(INSIDE):
        stand_in_line(run)
        confine(run)
    if slot and tree:
        freshen(slot, tree)
    code = call(a.command, environment(run, main), a.timeout)
    with contextlib.suppress(OSError):
        (SHARED / f"run-{run['pid']}.json").unlink()
    return code


def span(seconds):
    """A length of time in words."""
    minutes, seconds = divmod(int(seconds), 60)
    hours, minutes = divmod(minutes, 60)
    return f"{hours} h {minutes} min" if hours else f"{minutes} min {seconds} s" if minutes else f"{seconds} s"


def status():
    """Prints what runs, what waits and who has the slots."""
    with locked():
        runs, shared, _, why = outlook()
        flags = living("recording")
    going, waiting = [r for r in runs if r["started"]], [r for r in runs if not r["started"]]
    before, t = [processor_time(r) for r in going], time.monotonic()
    time.sleep(0.5)
    used = [processor_time(r) for r in going]
    t, limit, taken = time.monotonic() - t, limits(), sum(len(r["cpus"]) for r in going)
    print(f"{taken} of {len(shared)} threads taken; {os.cpu_count() - len(shared)} more are the person's at the PC\n"
          f"(a build gets {limit['build']}, a test {limit['test']}, a sim {limit['sim']}, a game {limit['game']}; "
          f"{limit['games at once']} games at once)")

    def show(r, since, threads, note=""):
        slot = f", slot {r['slot']}" if r["slot"] else ""
        print(f"  {r['kind']}: {threads}, since {clock(since)} ({span(time.time() - since)}), {r['who']}{slot}{note}")
        print(f"      {r['command'][:150]}")

    for r, was, now in zip(going, before, used):
        busy = f" ({(now - was) / t:.1f} in use)" if None not in (was, now) else ""
        show(r, r["started"], f"{len(r['cpus'])} threads{busy}")
    if waiting:
        print("in line:")
    for r in waiting:
        show(r, r["since"], f"{r['threads']} threads", f". Waits: {why[r['pid']] or 'starts now'}")
    for r in flags:
        print(f"xemu records (pid {r['pid']}) since {clock(r['since'])}: one build at a time")
    for n, owner in ((n, slot_owner(n)) for n in range(1, 10)):
        if owner:
            print(f"slot {n}: {owner}")


def clock(t):
    """A time of day."""
    return time.strftime("%H:%M", time.localtime(t))


def recording(a):
    """Sets or clears the flag of an xemu that records."""
    pids = [] if a.state == "off" else [a.pid] if a.pid else xemus()  # not `locked`: tasklist takes its time
    with locked():
        flags = living("recording")
        if a.state == "off":
            if not a.pid and len(flags) > 1:
                sys.exit("heavy: more than one xemu records: give --pid, yours")
            for r in flags:
                if a.pid in (None, r["pid"]):
                    (SHARED / f"recording-{r['pid']}.json").unlink()
            return
        started = born(pids[0]) if len(pids) == 1 else None
        if not started:
            sys.exit(f"heavy: {len(pids)} xemu processes run: give --pid, yours" if not a.pid
                     else f"heavy: no process {a.pid} runs")
        save("recording", {"pid": pids[0], "born": started, "since": time.time()})
        builds = [r["who"] for r in living("run") if r["started"] and r["kind"] in ("build", "test")]
    if len(builds) > 1:
        print(f"{len(builds)} builds still run; wait until one is left: " + ", ".join(builds))


def xemus():
    """The pids of the xemu processes."""
    out = subprocess.run(["tasklist", "/FI", "IMAGENAME eq xemu*", "/FO", "CSV", "/NH"], capture_output=True, text=True,
                         errors="replace").stdout
    return [int(line.split('","')[1]) for line in out.splitlines() if line.lower().startswith('"xemu')]


def main():
    """The command line."""
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    sys.stderr.reconfigure(encoding="utf-8", errors="replace")
    argv = sys.argv[1:]
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter,
                                usage=argparse.SUPPRESS)
    if argv and argv[0] in ("status", "take", "free", "recording"):
        sub = p.add_subparsers(dest="do")
        sub.add_parser("status")
        t = sub.add_parser("take")
        t.add_argument("slot", type=int)
        t.add_argument("worktree", nargs="?", type=Path)
        sub.add_parser("free").add_argument("slot", type=int)
        r = sub.add_parser("recording")
        r.add_argument("state", choices=("on", "off"))
        r.add_argument("--pid", type=int)
        a = p.parse_args(argv)
        if a.do == "status":
            status()
        elif a.do == "recording":
            recording(a)
        else:
            give(a)
        return 0
    p.add_argument("--slot", type=int)
    p.add_argument("--threads", type=int)
    p.add_argument("--kind", choices=KINDS)
    p.add_argument("--timeout", type=float)
    at = argv.index("--") if "--" in argv else len(argv)
    a = p.parse_args(argv[:at])
    a.command = argv[at + 1:]
    if not a.command:
        p.error("no command: heavy.py [--slot N] [--threads N] [--kind KIND] -- COMMAND ...")
    return start(a)


def give(a):
    """Gives a slot to a worktree, or to nobody, unless another worktree's run is in it right now."""
    slot_folder(a.slot)
    tree = None
    if a.do == "take":
        tree = a.worktree.resolve() if a.worktree else here()[0]
        if not tree or not tree.is_dir():
            sys.exit("heavy: no worktree here: run it in yours, or name it")
    with locked():
        owner = slot_owner(a.slot)
        busy = next((r for r in living("run") if r["slot"] == a.slot), None)
        if busy and not (tree and owner and owner.samefile(tree)):
            sys.exit(f"heavy: {busy['who']} is building in slot {a.slot}")
        take_slot(a.slot, tree)
    print(f"slot {a.slot}: {tree or 'nobody'}" + (f" (had it: {owner})" if owner and owner != tree else ""))


if __name__ == "__main__":
    try:
        code = main()
    except KeyboardInterrupt:
        code = 130
    # Windows' crash codes (0xC0000005 ...) don't fit the signed number sys.exit takes
    sys.exit(code - (1 << 32) if code and code > 0x7FFFFFFF else code)
