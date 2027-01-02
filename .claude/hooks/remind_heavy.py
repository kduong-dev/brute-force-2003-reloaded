"""PreToolUse reminder: heavy runs go through tools/heavy.py.

The launcher keeps each build, test and game run to a few threads, and in line with the others (CLAUDE.md, "Building
and running"). This tells an agent whose command starts one without it. It stops nothing: the agent reads the note
beside the command's result. An error in here lets the command through without a word.

Reads the hook payload (JSON) on stdin; the note goes out as `additionalContext`, with exit code 0. settings.json
passes over the hook where the file is missing (an older branch in the main checkout): python would exit with 2, and
that blocks the command.
"""
import json
import re
import sys
from pathlib import Path

LAUNCHER = Path(__file__).resolve().parents[2] / "tools/heavy.py"
# what heavy.py calls each kind, in words
NAMES = {"build": "a build", "test": "a test run", "game": "a game run"}


def note(line, powershell, folder):
    """What to tell the agent about its line, or None."""
    if not re.search("cargo|bf_|glb_viewer|BruteForceReloaded", line, re.I):
        return None
    sys.path.append(str(LAUNCHER.parent))
    from heavy import kind_of
    from shell_commands import commands
    kinds = [kind_of(c.words) for c in commands(line, powershell, folder) if not c.heavy]
    found = [name for kind, name in NAMES.items() if kind in kinds]
    return found and (
        f"This line starts {' and '.join(found)} without tools/heavy.py, so nothing limits its threads, and the other "
        'heavy runs on this PC don\'t know of it (CLAUDE.md, "Building and running"). The launcher goes in front of '
        f'the command, and environment variables in front of that: python "{LAUNCHER.as_posix()}" [--slot N] -- '
        "COMMAND. Its `status` shows what runs.")


def main():
    """Reads the payload and prints the note, if there is one."""
    payload = json.load(sys.stdin)
    line = (payload.get("tool_input") or {}).get("command") or ""
    text = note(line, payload.get("tool_name") == "PowerShell", payload.get("cwd"))
    if text:
        print(json.dumps({"hookSpecificOutput": {"hookEventName": "PreToolUse", "additionalContext": text}}))


if __name__ == "__main__":
    try:
        main()
    except Exception:
        pass
