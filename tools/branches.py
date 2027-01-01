#!/usr/bin/env python3
"""branches.py - which working branches are behind main, and bring the easy ones up to date.

usage:
  branches.py [check] [BRANCH ...]
      Lists every working branch: how many commits it is behind and ahead of main, and what merging
      main into it would do. Changes nothing (the merge is tried with `git merge-tree`, in memory).
        up to date      main is in it already
        clean           main merges without a conflict
        conflict        somebody has to settle it; the files are listed
        changelog       it merges, but one of the branch's own lines would leave `## [Unreleased]`
                        for another section of CHANGELOG.md, which git does without a conflict
      "in use" is a branch whose worktree has changes that aren't committed.
  branches.py merge (--all | BRANCH ...) [--skip BRANCH ...]
      Merges main into the branches that are "clean". The others are left as they are and listed. A
      branch in use is passed over. Nothing is pushed, built or tested: do that next. Don't name a
      branch somebody is building from, and --skip another person's (Codex's).
  branches.py test SLOT BRANCH ...
      Builds each branch with no warnings allowed and runs both test suites, one branch after the
      other, in the build slot SLOT (bf_slot1 ... bf_slot5, which must be free) and a worktree of its
      own, `.claude/worktrees/branches-test`. Needs the game data. The logs are in the system's
      temporary folder, in bf-branches/.

Working branches are feature/, bugfix/, hotfix/, ai/, chore/ and release/, without the preview
(chore/unreleased-preview), which is made anew after a release. `merge --all` leaves release/ out: name
a release branch to merge main into it.

Exit status 1 if a branch is behind (check), was left behind (merge) or failed (test).
"""
import argparse
import os
import subprocess
import sys
import tempfile
from pathlib import Path

MAIN = "main"
# the branch folders of CLAUDE.md's "Branches"; ai/ is older than the rule
KINDS = ("feature", "bugfix", "hotfix", "ai", "chore", "release")
PREVIEW = "chore/unreleased-preview"
SLOTS = Path("D:/cargo-target")
TRAILER = "Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"


def git(*args, cwd=None, ok=(0,)):
    """Runs git and returns its exit status and output; stops the program on a status not in `ok`."""
    r = subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if r.returncode not in ok:
        sys.exit(f"git {' '.join(args)}: {(r.stderr or r.stdout).strip()}")
    return r.returncode, r.stdout


def branches(names):
    """The working branches' names, or `names` once each is known to be a local branch."""
    refs = git("for-each-ref", "--format=%(refname:short)", *(f"refs/heads/{k}" for k in KINDS))[1].split()
    for n in names:
        if git("rev-parse", "--verify", "--quiet", f"refs/heads/{n}", ok=(0, 1))[0]:
            sys.exit(f"no local branch {n}")
        if n in (MAIN, PREVIEW):
            sys.exit(f"{n} isn't a working branch")
    return list(names) or [r for r in refs if r != PREVIEW]


def worktrees():
    """The worktree of each branch that is checked out somewhere."""
    found, path = {}, None
    for line in git("worktree", "list", "--porcelain")[1].splitlines():
        if line.startswith("worktree "):
            path = line[9:]
        elif line.startswith("branch refs/heads/"):
            found[line[18:]] = path
    return found


def changelog(tree):
    """CHANGELOG.md in `tree` as (section, entry) pairs, the section being its `## [..]` heading."""
    section, entries = "", []
    for line in git("show", f"{tree}:CHANGELOG.md", ok=(0, 128))[1].splitlines():
        if line.startswith("## "):
            section = line
        elif line.startswith("- "):
            entries.append((section, line.strip()))
    return entries


def moved_lines(branch, tree):
    """The branch's own unreleased changelog lines that aren't under `## [Unreleased]` in `tree`."""
    base = git("merge-base", MAIN, branch)[1].strip()
    old = {e for _, e in changelog(base)}
    main = {e for _, e in changelog(MAIN)}
    kept = {e for s, e in changelog(tree) if "[Unreleased]" in s}
    return [e for s, e in changelog(branch) if "[Unreleased]" in s and e not in old | main | kept]


def state(branch, trees):
    """What merging main into `branch` would do."""
    behind, ahead = (int(n) for n in git("rev-list", "--left-right", "--count", f"{MAIN}...{branch}")[1].split())
    s = {"branch": branch, "behind": behind, "ahead": ahead, "what": "up to date", "notes": [], "tree": None}
    path = trees.get(branch)
    s["path"] = path
    s["in_use"] = bool(path and git("status", "--porcelain", cwd=path)[1].strip())
    if behind:
        code, out = git("merge-tree", "--write-tree", "--name-only", "--no-messages", branch, MAIN, ok=(0, 1))
        tree, *files = out.split("\n")
        s["tree"] = tree
        if code:
            s["what"], s["notes"] = "conflict", sorted({f for f in files if f})
        else:
            moved = moved_lines(branch, tree)
            s["what"], s["notes"] = ("changelog", moved) if moved else ("clean", [])
    return s


def show(states):
    """Prints the list, the branches that need work first."""
    order = {"conflict": 0, "changelog": 1, "clean": 2, "up to date": 3}
    width = max((len(s["branch"]) for s in states), default=0)
    for s in sorted(states, key=lambda s: (order[s["what"]], s["branch"])):
        print(f"{s['branch']:<{width}}  behind {s['behind']:>3}  ahead {s['ahead']:>3}  {s['what']}"
              + ("  (in use)" if s["in_use"] else ""))
        for n in s["notes"]:
            print(f"    {n[:110]}")
    count = {k: sum(s["what"] == k for s in states) for k in order}
    print(", ".join(f"{n} {k}" for k, n in count.items() if n) or "no working branches")


def merge(states):
    """Merges main into the clean branches and returns (merged, left behind)."""
    done, left = [], []
    for s in states:
        if s["what"] == "up to date":
            continue
        name = s["branch"]
        if s["what"] != "clean" or s["in_use"]:
            left.append(s)
            continue
        message = ["-m", f"Merge {MAIN} into {name}", "-m", TRAILER]
        if s["path"]:
            git("merge", "--no-ff", MAIN, *message, cwd=s["path"])
        else:
            # checked out nowhere: the tree merge-tree made is the merge, so no worktree is needed
            old = git("rev-parse", f"refs/heads/{name}")[1].strip()
            new = git("commit-tree", s["tree"], "-p", old, "-p", MAIN, *message)[1].strip()
            git("update-ref", "-m", f"merge {MAIN}", f"refs/heads/{name}", new, old)
        done.append(name)
    return done, left


def build_and_test(slot, names):
    """Builds and tests each branch in `slot`; returns the ones that failed."""
    root = Path(git("rev-parse", "--path-format=absolute", "--git-common-dir")[1].strip()).parent
    tree, logs = root / ".claude/worktrees/branches-test", Path(tempfile.gettempdir()) / "bf-branches"
    if not (SLOTS / slot).is_dir():
        sys.exit(f"no build slot {SLOTS / slot}")
    logs.mkdir(exist_ok=True)
    if not tree.is_dir():
        git("worktree", "add", "--detach", str(tree), MAIN, cwd=root)
    if git("status", "--porcelain", cwd=tree)[1].strip():
        sys.exit(f"{tree} has changes that aren't committed")
    env = os.environ | {"CARGO_TARGET_DIR": str(SLOTS / slot), "CARGO_INCREMENTAL": "0", "BF_MUTE": "1",
                        "BF_DATA_DIR": str(root / "Brute Force/data")}
    failed = []
    for name in names:
        git("checkout", "--detach", name, cwd=tree)
        # a slot another tree used last can hand back that tree's library as fresh (CLAUDE.md, "Building")
        (tree / "viewer/src/lib.rs").touch()
        log, good = logs / (name.replace("/", "-") + ".log"), True
        with open(log, "w", encoding="utf-8") as f:
            for args in (["build", "--bins", "--locked"], ["test", "--locked", "--lib", "--bin", "bf_play"]):
                good = good and subprocess.run(["cargo", *args, "-j", "4"], cwd=tree / "viewer", env=env, stdout=f,
                                               stderr=subprocess.STDOUT).returncode == 0
        text = log.read_text(encoding="utf-8", errors="replace").splitlines()
        warnings = sum(line.startswith("warning") for line in text)
        good = good and not warnings
        print(f"{name}: {'pass' if good else 'FAIL'}, {warnings} warnings, {log}", flush=True)
        for line in text:
            if line.startswith("test result"):
                print(f"    {line}", flush=True)
        if not good:
            failed.append(name)
    return failed


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    argv = sys.argv[1:]
    if not argv or argv[0] not in ("check", "merge", "test", "-h", "--help"):
        argv = ["check", *argv]
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="command", required=True)
    c = sub.add_parser("check")
    c.add_argument("branch", nargs="*")
    m = sub.add_parser("merge")
    m.add_argument("branch", nargs="*")
    m.add_argument("--all", action="store_true")
    m.add_argument("--skip", nargs="+", default=[])
    t = sub.add_parser("test")
    t.add_argument("slot")
    t.add_argument("branch", nargs="+")
    a = p.parse_args(argv)
    names = branches(a.branch)
    if a.command == "test":
        sys.exit(bool(build_and_test(a.slot, names)))
    if a.command == "merge":
        if bool(a.branch) == a.all:
            p.error("merge: name the branches, or give --all")
        names = [n for n in names if n not in a.skip and not (a.all and n.startswith("release/"))]
    trees = worktrees()
    states = [state(n, trees) for n in names]
    if a.command == "check":
        show(states)
        sys.exit(any(s["behind"] for s in states))
    done, left = merge(states)
    print("merged, now build and test: " + (" ".join(done) or "none"))
    if left:
        print("left behind:")
        show(left)
    sys.exit(bool(left))


if __name__ == "__main__":
    main()
