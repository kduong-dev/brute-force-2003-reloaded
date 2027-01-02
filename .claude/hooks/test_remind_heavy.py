#!/usr/bin/env python3
"""test_remind_heavy.py - feeds the reminder hook lines as agents write them, and checks which it speaks up for:
python .claude/hooks/test_remind_heavy.py
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from remind_heavy import LAUNCHER, note

ROOT = LAUNCHER.parents[1]
# lines that start a heavy run, and what the note calls it
HEAVY = {
    "cargo build": "a build",
    "cd viewer && CARGO_INCREMENTAL=0 cargo build --bins -j 4 2>&1 | tail -5": "a build",
    "touch src/lib.rs; nice -n 10 cargo check --bin bf_play": "a build",
    "cargo +stable test --lib > out.txt 2>&1 &": "a test run",
    'timeout 600 bash -c "cd viewer && cargo test --bin bf_play"': "a test run",
    "BF_MAP=sdm_e34 BF_CAPTURE=x BF_CAPTURE_FRAMES=90 cargo run -q --bin bf_play": "a build",
    'for m in e34 m04_a; do BF_MAP=$m "D:/cargo-target/bf_slot1/debug/bf_play.exe"; done': "a game run",
    'EXE="C:/scratch/the old/bf_play_before.exe"; BF_MAP=e34 "$EXE" | /usr/bin/tail -5': "a game run",
    "BF_LEVEL_DUMP=1 exe/bf_level.exe e34 > e34.txt": "a game run",
    'BF_MUTE=1 "C:/scratch/the zip/BruteForceReloaded.exe"': "a game run",
    "cargo build --bins && BF_MAP=e34 ./bf_play_old.exe": "a build and a game run",
    "if ! cargo build; then echo failed; fi": "a build",
    "python tools/heavy.py status; cargo build": "a build",
    "(cd viewer; cargo build)": "a build",
}
# the same in PowerShell
HEAVY_PS = {
    "cargo build --bins 2>&1 | Select-Object -Last 5": "a build",
    "$env:CARGO_TARGET_DIR = 'D:\\cargo-target\\bf_slot1'; cd 'C:\\XBE Mod\\viewer'; cargo test": "a test run",
    "$env:BF_MAP='e34'\n& \"D:\\cargo-target\\bf_slot1\\debug\\bf_play.exe\"": "a game run",
    "$out = cargo build": "a build",
}
# lines it has nothing to say about
LIGHT = (
    "cargo --version", "cargo tree -i bevy", "cargo build --help", "which cargo", "command -v cargo",
    "grep -rn 'cargo build' viewer/docs", 'rg "cargo test|bf_play" -l', "echo cargo build", "cat bf_play.log",
    "tail -5 build.log # of the cargo build", "ls D:/cargo-target/bf_slot1/debug/bf_play.exe",
    "export BF_MAP=e34; /usr/bin/tail -5 bf_play.log", "BF_MAP=e34 C:/Python/python.exe bf_play_logs.py",
    "git log --grep='cargo test'",
    'git commit -m "Say why cargo build fails; cargo test too"',
    "git commit -F - <<'EOF'\nBuild it\n\ncargo build --bins && cargo test\nEOF",
    "git commit -m \"$(cat <<'EOF'\nDon't start it bare\n\ncargo build\nEOF\n)\"",
    "cat > run.sh <<E\ncargo build\nE\nchmod +x run.sh",
    "python tools/heavy.py --slot 1 -- cargo build --bins",
    'BF_MAP=e34 python "C:/Users/Kevin/projects/github/XBE Mod/tools/heavy.py" -- D:/bf_slot1/debug/bf_play.exe',
    'python ../tools/heavy.py --slot 2 -- bash -c "cargo build --bins && cargo test --lib"',
    'H="python tools/heavy.py --slot 1 --"; $H cargo test',
    "python tools/branches.py test bf_slot1 feature/x", "BF_MAP=e34 bash run.sh", "BF_MAP=e34 ./run.sh",
)


class Reminder(unittest.TestCase):
    """The lines above, and the hook as Claude Code starts it."""

    def test_it_speaks_up_for_heavy_runs(self):
        for lines, powershell in (HEAVY, False), (HEAVY_PS, True):
            for line, what in lines.items():
                with self.subTest(line):
                    self.assertIn(f"starts {what} without", note(line, powershell, str(ROOT)) or "nothing")

    def test_it_is_silent_otherwise(self):
        for line in LIGHT:
            for powershell in False, True:
                # Bash's loops and heredocs say something else in PowerShell
                if not (powershell and ("<<" in line or "$H" in line)):
                    with self.subTest(line, powershell=powershell):
                        self.assertFalse(note(line, powershell, str(ROOT)))

    def hook(self, payload, root=ROOT):
        """The hook's exit code and output, started by the line in settings.json."""
        groups = json.loads((ROOT / ".claude/settings.json").read_text("utf-8"))["hooks"]["PreToolUse"]
        line, = (h["command"] for g in groups for h in g["hooks"] if "remind_heavy" in h["command"])
        r = subprocess.run([shutil.which("bash"), "-c", line], input=payload, capture_output=True, text=True,
                           env=os.environ | {"CLAUDE_PROJECT_DIR": str(root)})
        return r.returncode, r.stdout

    def test_the_hook_itself(self):
        def payload(line):
            return json.dumps({"tool_name": "Bash", "tool_input": {"command": line}, "cwd": str(ROOT)})
        code, out = self.hook(payload("cargo build"))
        answer = json.loads(out)["hookSpecificOutput"]
        self.assertEqual((code, sorted(answer)), (0, ["additionalContext", "hookEventName"]))
        self.assertIn(LAUNCHER.as_posix(), answer["additionalContext"])
        for silent in payload("cargo --version"), "no payload", "[1]", "{}":
            self.assertEqual(self.hook(silent), (0, ""))
        # a checkout without the hook, or without the launcher
        with tempfile.TemporaryDirectory() as folder:
            self.assertEqual(self.hook(payload("cargo build"), folder), (0, ""))
            shutil.copytree(Path(__file__).parent, Path(folder) / ".claude/hooks")
            self.assertEqual(self.hook(payload("cargo build"), folder), (0, ""))


if __name__ == "__main__":
    unittest.main()
