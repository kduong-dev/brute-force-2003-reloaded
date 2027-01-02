#!/usr/bin/env python3
"""test_heavy.py - checks tools/heavy.py: the line's order, and real runs of small stand-in programs that mostly
sleep, in a shared folder and build slots of their own. It takes about half a minute:  python tools/test_heavy.py
"""
import json
import os
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

TMP = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
SHARED = Path(TMP.name) / "heavy"
os.environ["BF_HEAVY_DIR"] = str(SHARED)
for name in ("BF_HEAVY_RUN", "CARGO_TARGET_DIR", "CARGO_BUILD_JOBS", "RUST_TEST_THREADS", "BF_MAP"):
    os.environ.pop(name, None)
import heavy  # noqa: E402  (it reads BF_HEAVY_DIR)

HEAVY = [sys.executable, heavy.__file__]
# a program that says it has started, sleeps and ends well
SLEEP = [sys.executable, "-c", "import sys, time; print('on', flush=True); time.sleep(float(sys.argv[1]))"]
# prints the threads it may use, its priority class and some of its environment
LOOK = [sys.executable, "-c", "import ctypes as c, json, os; k = c.windll.kernel32; p = c.c_void_p(-1); "
        "a, s = c.c_size_t(), c.c_size_t(); k.GetProcessAffinityMask(p, c.byref(a), c.byref(s)); "
        "print(json.dumps([a.value.bit_count(), k.GetPriorityClass(p), dict(os.environ)]))"]
# starts a program that sleeps for a minute, and prints that one's pid
CHILD = ("import subprocess, sys, time; "
         "print(subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(60)']).pid, flush=True); ")


def run(*args, **options):
    """heavy.py with these arguments, its output caught."""
    return subprocess.run([*HEAVY, *args], capture_output=True, text=True, **options)


def begin(*args):
    """heavy.py started with these arguments; its command's output can be read."""
    return subprocess.Popen([*HEAVY, *args], stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)


def runs():
    """The runs in the shared folder that still live."""
    with heavy.locked():
        return heavy.living("run")


def soon(what, seconds=10):
    """Waits for something to become true."""
    end = time.monotonic() + seconds
    while not what() and time.monotonic() < end:
        time.sleep(0.05)
    return what()


class Line(unittest.TestCase):
    """The order of the line, with made-up runs."""

    def why(self, *entries, spare, recording=False, now=0.0):
        """`plan`'s answer for entries (kind, threads, started, since), as a list without the started ones."""
        entries = [{"pid": i, "who": f"run {i}", "kind": k, "threads": t, "started": s, "since": at}
                   for i, (k, t, s, at) in enumerate(entries)]
        why = heavy.plan(entries, spare, 3, recording, now)
        return [why[e["pid"]] for e in entries if not e["started"]]

    def test_a_fourth_game_waits_and_others_pass_it(self):
        game = ("game", 2, 1.0, 0.0)
        self.assertEqual(self.why(game, game, game, ("game", 2, None, 1.0), ("build", 4, None, 2.0), spare=10),
                         ["3 games run, 3 at most", None])

    def test_those_ahead_have_their_threads_first(self):
        self.assertEqual(self.why(("build", 4, None, 1.0), ("build", 4, None, 2.0), ("sim", 8, None, 3.0), spare=8),
                         [None, None, "needs 8 threads, 0 free"])

    def test_small_runs_pass_a_big_one_for_a_while_only(self):
        big, small = ("sim", 8, None, 0.0), ("build", 4, None, 1.0)
        self.assertEqual(self.why(big, small, spare=4, now=10.0), ["needs 8 threads, 4 free", None])
        self.assertEqual(self.why(big, small, spare=4, now=heavy.PATIENCE + 1.0),
                         ["needs 8 threads, 4 free", "run 0 has waited longest"])

    def test_one_build_while_xemu_records(self):
        entries = ("build", 4, 1.0, 0.0), ("test", 8, None, 1.0), ("sim", 8, None, 2.0)
        self.assertEqual(self.why(*entries, spare=12, recording=True), ["xemu records: one build at a time", None])
        self.assertEqual(self.why(*entries, spare=16), [None, None])

    def test_the_person_keeps_whole_fast_cores(self):
        # an i5-13600K: six fast cores with two threads each, eight slow ones with one
        pc = [(1, [2 * i, 2 * i + 1]) for i in range(6)] + [(0, [12 + i]) for i in range(8)]
        shared = heavy.shared_threads(pc, 4)
        self.assertEqual(shared, [0, 2, 4, 6, *range(12, 20), 1, 3, 5, 7])
        self.assertEqual(len(heavy.shared_threads(heavy.cores(), 0)), os.cpu_count())

    def test_the_kind_comes_from_the_command(self):
        for command, kind in {
                "cargo build --bins": "build", "cargo +stable --config x check": "build", "cargo test --lib": "test",
                "cargo run -q --bin bf_play -- --test": "game", "cargo run --bin bf_level": "build",
                "D:\\cargo-target\\bf_slot1\\debug\\bf_play.exe": "game", "exe/bf_play_old.exe --test": "game",
                "cargo --version": None, "cargo tree -p build": None, "cargo build --help": None, "cargo": None,
                "python sim.py": None, "old/new.exe": None}.items():
            self.assertEqual(heavy.kind_of(command.split(), {}), kind, command)
        self.assertEqual(heavy.kind_of(["old/new.exe"], {"BF_MAP": "e34"}), "game")


class Runs(unittest.TestCase):
    """Real runs."""

    def setUp(self):
        SHARED.mkdir(exist_ok=True)
        # four threads for all, one left free or more, whatever PC this is
        self.limits(build=1, test=2, sim=2, game=1)

    def limits(self, **changes):
        """Writes limits.json with these, and four threads to share."""
        changes["free"] = os.cpu_count() - 4
        (SHARED / "limits.json").write_text(json.dumps(changes))

    def test_output_and_exit_code_come_through(self):
        program = [sys.executable, "-c", "import ctypes, os, sys; d = sys.stdin.buffer.read(); "
                   "os.write(1, b'out\\n\\r\\x00' + d); os.write(2, b'err'); "
                   "ctypes.windll.kernel32.ExitProcess(int(sys.argv[1]))"]
        for code in "0", "1", "101", str(0xC0000005):
            alone = subprocess.run([*program, code], input=b"in", capture_output=True)
            held = subprocess.run([*HEAVY, "--", *program, code], input=b"in", capture_output=True)
            self.assertEqual((alone.returncode, held.returncode), (int(code), int(code)))
            self.assertEqual((held.stdout, held.stderr), (alone.stdout, alone.stderr))
        self.assertEqual(run("--", "no-such-program").returncode, 127)
        self.assertEqual(runs(), [])

    def test_the_limit_reaches_all_it_starts(self):
        inner = [sys.executable, "-c", f"import subprocess; subprocess.run({LOOK!r})"]
        threads, priority, env = json.loads(run("--threads", "3", "--kind", "test", "--", *inner).stdout)
        self.assertEqual((threads, priority), (3, 0x4000))  # BELOW_NORMAL_PRIORITY_CLASS
        # the build of a test run keeps to a build's threads
        self.assertEqual((env["RUST_TEST_THREADS"], env["CARGO_BUILD_JOBS"]), ("3", "1"))
        self.assertGreaterEqual(int(env["SCCACHE_SERVER_PORT"]), heavy.CACHE_PORT)

    def test_stopping_it_stops_all_it_started_and_only_that(self):
        tree = [sys.executable, "-c", CHILD + "time.sleep(60)"]
        other = subprocess.Popen(tree, stdout=subprocess.PIPE, text=True)
        beside = [other.pid, int(other.stdout.readline())]
        p = begin("--", *tree)
        mine = [p.pid, int(p.stdout.readline())]
        self.assertEqual(len(runs()), 1)
        p.kill()
        p.communicate()
        self.assertTrue(soon(lambda: not any(map(heavy.born, mine))), "its processes still run")
        self.assertEqual(runs(), [])
        self.assertTrue(all(map(heavy.born, beside)), "another's process was stopped too")
        for pid in beside:
            os.kill(pid, 9)
        other.communicate()

    def test_a_crash_and_a_time_limit_free_the_place(self):
        crash = [sys.executable, "-c", "import ctypes; ctypes.windll.kernel32.ExitProcess(0xC0000409)"]
        self.assertEqual(run("--", *crash).returncode, 0xC0000409)
        r = run("--timeout", "1", "--", *SLEEP, "30")
        self.assertEqual((r.returncode, r.stdout), (124, "on\n"))
        self.assertEqual(runs(), [])

    def test_what_is_left_running_is_stopped(self):
        left = int(run("--", sys.executable, "-c", CHILD).stdout)
        self.assertTrue(soon(lambda: not heavy.born(left)))

    def test_a_run_waits_for_its_threads(self):
        first = begin("--threads", "3", "--", *SLEEP, "3")
        first.stdout.readline()
        second = begin("--", *SLEEP, "0")
        self.assertTrue(soon(lambda: len(runs()) == 2))
        text = run("status").stdout
        self.assertIn("3 of 4 threads taken", text)
        self.assertIn("Waits: needs 2 threads, 1 free", text)
        out, err = second.communicate()
        self.assertIsNotNone(first.poll())
        self.assertEqual((second.returncode, out), (0, "on\n"))
        self.assertIn("waiting in line: needs 2 threads, 1 free", err)
        first.communicate()

    def test_runs_have_threads_of_their_own(self):
        several = [begin("--kind", "game", "--", *SLEEP, "1") for _ in range(3)]
        for p in several:
            p.stdout.readline()
        taken = [t for r in runs() for t in r["cpus"]]
        self.assertEqual((len(taken), len(set(taken))), (3, 3))
        for p in several:
            p.communicate()

    def test_inside_another_run_it_just_runs(self):
        inner = [*HEAVY, "--threads", "4", "--", *LOOK]
        r = run("--threads", "1", "--timeout", "20", "--", *inner)
        self.assertEqual(json.loads(r.stdout)[0], 1)
        self.assertEqual(r.stderr, "")

    def test_the_recording_flag_ends_with_its_process(self):
        xemu = subprocess.Popen([*SLEEP, "30"], stdout=subprocess.DEVNULL)
        self.assertEqual(run("recording", "on", "--pid", str(xemu.pid)).returncode, 0)
        first = begin("--kind", "build", "--", *SLEEP, "30")
        first.stdout.readline()
        second = begin("--kind", "build", "--", *SLEEP, "0")
        self.assertIn("xemu records: one build at a time", second.stderr.readline())
        xemu.kill()
        xemu.wait()
        self.assertEqual(second.wait(10), 0)
        self.assertNotIn("xemu", run("status").stdout)
        for p in first, second:
            p.kill()
            p.communicate()
        self.assertEqual(run("recording", "on", "--pid", str(xemu.pid)).returncode, 1)


class Slots(unittest.TestCase):
    """Who has a build slot. Two repositories stand in for two worktrees."""

    def setUp(self):
        SHARED.mkdir(exist_ok=True)
        self.slot = SHARED.parent / "bf_slot1"
        self.slot.mkdir(exist_ok=True)
        self.trees = []
        for name in "one tree", "another":
            tree = SHARED.parent / name
            if not tree.exists():
                (tree / "viewer/src").mkdir(parents=True)
                (tree / "viewer/src/lib.rs").write_text("")
                for words in "init -q -b feature/x .", "-c user.name=t -c user.email=t commit -q --allow-empty -m x":
                    subprocess.run(["git", *words.split()], cwd=tree, check=True)
            self.trees.append(tree)
        (SHARED / "slot1.txt").unlink(missing_ok=True)
        (self.slot / "built-by.txt").unlink(missing_ok=True)

    def test_a_slot_belongs_to_the_worktree_that_builds_in_it(self):
        one, other = self.trees
        env = json.loads(run("--slot", "1", "--", *LOOK, cwd=one / "viewer").stdout)[2]
        self.assertEqual(Path(env["CARGO_TARGET_DIR"]), self.slot)
        self.assertEqual((env["CARGO_INCREMENTAL"], Path(env["BF_DATA_DIR"])), ("0", one / "Brute Force/data"))
        self.assertTrue(heavy.slot_owner(1).samefile(one))
        r = run("--slot", "1", "--", *LOOK, cwd=other)
        self.assertEqual((r.returncode, r.stdout), (3, ""))
        self.assertIn("one tree", r.stderr)
        # a slot named in the environment is the same slot
        r = run("--", *LOOK, cwd=other, env=os.environ | {"CARGO_TARGET_DIR": str(self.slot)})
        self.assertEqual(r.returncode, 3)
        self.assertEqual(run("take", "1", cwd=other).returncode, 0)
        self.assertEqual(run("--slot", "1", "--", *LOOK, cwd=other).returncode, 0)
        self.assertEqual(run("free", "1").returncode, 0)
        self.assertIsNone(heavy.slot_owner(1))
        self.assertEqual(run("--slot", "7", "--", *LOOK, cwd=other).returncode, 1)

    def test_an_owner_written_by_hand(self):
        one, _ = self.trees
        quoted = f'"{one.as_posix()}"\nsince this morning'
        for text, code in (f"{one}\r\n", "utf-16"), (quoted, "utf-8"), (one, "utf-8-sig"):
            (SHARED / "slot1.txt").write_bytes(str(text).encode(code))
            self.assertTrue(heavy.slot_owner(1).samefile(one))
        (SHARED / "slot1.txt").write_text(str(one.parent / "removed"))
        self.assertIsNone(heavy.slot_owner(1))

    def test_another_trees_products_are_not_taken_for_fresh(self):
        one, other = self.trees
        library = one / "viewer/src/lib.rs"
        for tree, touched in (one, True), (one, False), (other, False), (one, True):
            os.utime(library, (0, 0))
            run("take", "1", cwd=tree)
            self.assertEqual(run("--slot", "1", "--", *LOOK, cwd=tree).returncode, 0)
            self.assertEqual(library.stat().st_mtime > 0, touched)


if __name__ == "__main__":
    unittest.main()
