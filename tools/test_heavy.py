#!/usr/bin/env python3
"""test_heavy.py - checks tools/heavy.py, and the `test` of tools/branches.py, which goes through it: the line's
order, and real runs of small stand-in programs that mostly sleep, in a shared folder and build slots of their own.
It takes about half a minute:  python tools/test_heavy.py
"""
import argparse
import contextlib
import json
import os
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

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
                "cargo run -q --bin bf_play -- --test": "build", "cargo +nightly r --bin bf_level": "build",
                "D:\\cargo-target\\bf_slot1\\debug\\bf_play.exe": "game", "exe/bf_play_old.exe --test": "game",
                "./bf_level": "game", "bf_viewer.exe": "game", "zip/BruteForceReloaded.exe": "game",
                "cargo --version": None, "cargo tree -p build": None, "cargo build --help": None, "cargo": None,
                "python sim.py": None, "C:/Python/python.exe sim.py": None, "/usr/bin/tail -5 bf_play.log": None,
                "old/new.exe": None}.items():
            self.assertEqual(heavy.kind_of(command.split()), kind, command)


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

    def test_recording_looks_for_xemu_before_it_takes_the_lock(self):
        """And asks when it started only once: it may end in between."""
        inside, saved, started = [], [], iter([123])

        @contextlib.contextmanager
        def locked():
            inside.append(True)
            yield
            inside.clear()

        def xemus():
            self.assertFalse(inside, "the others wait for tasklist")
            return [7]

        with mock.patch.multiple(heavy, locked=locked, xemus=xemus, born=lambda pid: next(started, None),
                                 living=lambda kind: [], save=lambda kind, entry: saved.append(entry)):
            heavy.recording(argparse.Namespace(state="on", pid=None))
        self.assertEqual([(e["pid"], e["born"]) for e in saved], [(7, 123)])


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

        def built(tree):
            """Builds in `tree` through the launcher, and says whether that tree's library counted as changed."""
            library = tree / "viewer/src/lib.rs"
            os.utime(library, (0, 0))
            self.assertEqual(run("--slot", "1", "--", *LOOK, cwd=tree).returncode, 0)
            return library.stat().st_mtime > 0

        self.assertEqual((built(one), built(one)), (True, False))
        run("take", "1", cwd=one)  # it has the slot already
        self.assertFalse(built(one))
        run("take", "1", cwd=other)
        self.assertEqual((built(other), built(other)), (True, False))
        run("take", "1", cwd=one)
        self.assertEqual((built(one), built(one)), (True, False))
        # the other one builds with cargo alone, which leaves no mark, or anybody does while the slot is free
        for away in ("take", "1", str(other)), ("free", "1"):
            self.assertEqual(run(*away).returncode, 0)
            run("take", "1", cwd=one)
            self.assertEqual((built(one), built(one)), (True, False), away)

    def test_a_slot_for_the_time_of_a_process(self):
        one, other = self.trees
        holder = subprocess.Popen([*SLEEP, "30"], stdout=subprocess.DEVNULL)
        with heavy.locked():
            heavy.take_slot(1, one, holder.pid)
        self.assertTrue(heavy.slot_owner(1).samefile(one))
        self.assertEqual(run("--slot", "1", "--", *LOOK, cwd=other).returncode, 3)
        # Windows gives a pid again: one that started at another time is another process
        file = SHARED / "slot1.txt"
        text = file.read_text("utf-8")
        file.write_text(text.replace(str(heavy.born(holder.pid)), "1"), "utf-8")
        self.assertIsNone(heavy.slot_owner(1))
        file.write_text(text, "utf-8")
        self.assertTrue(heavy.slot_owner(1).samefile(one))
        holder.kill()
        holder.wait()
        self.assertIsNone(heavy.slot_owner(1))
        self.assertNotIn("slot 1", run("status").stdout)
        self.assertEqual(run("--slot", "1", "--", *LOOK, cwd=other).returncode, 0)
        self.assertTrue(heavy.slot_owner(1).samefile(other))


class Branches(unittest.TestCase):
    """`branches.py test`, with a stand-in for cargo."""

    # notes its pid, its slot and its words, prints what a good test run does, and sleeps while there is a file "hold"
    CARGO = ("import os, sys, time; from pathlib import Path; here = Path(__file__).parent\n"
             "call = [os.getpid(), os.environ['CARGO_TARGET_DIR'], *sys.argv[1:]]\n"
             "with open(here / 'log', 'a') as f: print(*call, file=f)\n"
             "if 'test' in sys.argv: print('test result: ok. 1 passed\\ntest result: ok. 2 passed')\n"
             "if (here / 'hold').exists(): time.sleep(60)\n")

    def setUp(self):
        SHARED.mkdir(exist_ok=True)
        (SHARED / "limits.json").unlink(missing_ok=True)
        (SHARED / "slot1.txt").unlink(missing_ok=True)
        folder = Path(TMP.name)
        self.repo, self.bin, self.slot = folder / "repository", folder / "bin", folder / "bf_slot1"
        self.slot.mkdir(exist_ok=True)
        if not self.repo.exists():
            (self.repo / "viewer/src").mkdir(parents=True)
            for name in "viewer/src/lib.rs", "viewer/build.rs":
                (self.repo / name).write_text("")
            for words in ("init -q -b main .", "add .", "-c user.name=t -c user.email=t commit -q -m x",
                          "branch feature/x"):
                subprocess.run(["git", *words.split()], cwd=self.repo, check=True, capture_output=True)
            self.bin.mkdir()
            (self.bin / "cargo.py").write_text(self.CARGO)
            (self.bin / "cargo.cmd").write_text(f'@"{sys.executable}" "{self.bin / "cargo.py"}" %*\n')
        (self.bin / "log").unlink(missing_ok=True)

    def start(self):
        """`branches.py test` of one branch; its output can be read."""
        env = os.environ | {"PATH": f"{self.bin}{os.pathsep}{os.environ['PATH']}", "TEMP": TMP.name, "TMP": TMP.name}
        return subprocess.Popen([sys.executable, Path(heavy.__file__).with_name("branches.py"), "test", "bf_slot1",
                                 "feature/x"], cwd=self.repo, env=env, stdout=subprocess.PIPE,
                                stderr=subprocess.PIPE, text=True)

    def calls(self):
        """What the stand-in was called with: its pid, the slot's folder and its words."""
        log = self.bin / "log"
        return [line.split(" ", 2) for line in log.read_text().splitlines()] if log.exists() else []

    def test_it_builds_and_tests_a_branch(self):
        p = self.start()
        out, err = p.communicate()
        self.assertEqual((p.returncode, err), (0, ""))
        self.assertRegex(out, r"^feature/x \w{8}: pass, 0 warnings")
        self.assertEqual([words for _, _, words in self.calls()],
                         ["build --bins --locked", "test --no-fail-fast --lib --bin bf_play --locked"])
        self.assertEqual({Path(slot) for _, slot, _ in self.calls()}, {self.slot})
        self.assertIsNone(heavy.slot_owner(1))

    def test_killed_it_leaves_nothing_behind(self):
        (self.bin / "hold").touch()
        try:
            p = self.start()
            self.assertTrue(soon(self.calls), "it didn't start")
            self.assertEqual(heavy.slot_owner(1).name, "branches-test-bf_slot1")
            second = self.start()
            self.assertIn("bf_slot1 is taken by", second.communicate()[1])
            p.kill()
            p.communicate()
            self.assertIsNone(heavy.slot_owner(1))
            self.assertTrue(soon(lambda: not heavy.born(int(self.calls()[0][0]))), "what it started runs on")
            self.assertEqual(runs(), [])
        finally:
            (self.bin / "hold").unlink()


if __name__ == "__main__":
    unittest.main()
