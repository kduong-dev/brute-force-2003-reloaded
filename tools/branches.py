#!/usr/bin/env python3
"""branches.py - which working branches are behind main, and bring the easy ones up to date.

usage:
  branches.py [check] [BRANCH ...]
      Lists every working branch: how many commits it is behind and ahead of main, and what merging
      main into it would do. Changes nothing (the merge is tried with `git merge-tree`, in memory).
        up to date      main is in it already
        clean           main merges without a conflict
        conflict        somebody has to settle it; the files are listed
        changelog       only CHANGELOG.md is in the way: both sides added lines, or git would put one
                        of the branch's own into a released version's section, which it does without a
                        conflict. `merge` settles it: main's file, with the branch's lines added under
                        `## [Unreleased]`
      "in use" is a branch whose worktree has changes that aren't committed, or a merge, rebase or
      cherry-pick in progress.
  branches.py merge (--all | BRANCH ...) [--skip BRANCH ...]
      Merges main into the branches that are "clean" or "changelog". The others are left as they are
      and listed, and so is a branch in use. Nothing is pushed, built or tested: do that next. Don't
      name a branch somebody is building from, and --skip another person's (Codex's).
  branches.py test SLOT BRANCH ...
      Builds each branch with no warnings allowed and runs both test suites, one branch after the
      other, through tools/heavy.py (which may have it wait in line), in the build slot SLOT (bf_slot1 ...
      bf_slot5, which must be free: it takes the slot for the time) and a worktree of the slot's own,
      `.claude/worktrees/branches-test-<slot>`. Needs the game data. The logs are in the system's
      temporary folder, in bf-branches/.

Working branches are feature/, bugfix/, hotfix/, ai/, chore/ and release/, without the preview
(chore/unreleased-preview), which is made anew after a release. `merge --all` leaves release/ out: name
a release branch to merge main into it.

Exit status 1 if a branch is behind (check), was left behind (merge) or failed (test).
"""
import argparse
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

MAIN = "main"
# the branch folders of CLAUDE.md's "Branches"; ai/ is older than the rule
KINDS = ("feature", "bugfix", "hotfix", "ai", "chore", "release")
PREVIEW = "chore/unreleased-preview"
# the order of a version's headings in CHANGELOG.md. Not `### Known issues`: what becomes of those at a
# release is for a person to say
HEADINGS = ("### Added", "### Changed", "### Removed", "### Fixed")
TRAILER = "Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"


class GitError(Exception):
    """A git command that failed."""


def git(*args, cwd=None, ok=(0,), env=None, stdin=None):
    """Runs git and returns its exit status and output; raises GitError on a status not in `ok`."""
    r = subprocess.run(["git", "--no-optional-locks", *args], cwd=cwd, capture_output=True, input=stdin,
                       env=os.environ | (env or {}))
    out = r.stdout.decode("utf-8", "replace")
    if r.returncode not in ok:
        raise GitError(f"git {' '.join(args[:3])}: {(r.stderr.decode('utf-8', 'replace') or out).strip()}")
    return r.returncode, out


def working_branches():
    """The names of the local branches under KINDS, without the preview."""
    refs = git("for-each-ref", "--format=%(refname:short)", *(f"refs/heads/{k}" for k in KINDS))[1].split()
    return [r for r in refs if r != PREVIEW]


def known(names, all_names):
    """Stops the program unless each name is a working branch, letter for letter (Windows would take
    another case for the same branch, and git wouldn't find its worktree)."""
    for n in names:
        if n not in all_names:
            sys.exit(f"no working branch {n}")
    return names


def worktrees():
    """Each worktree as (path, branch or None)."""
    found = []
    for block in git("worktree", "list", "--porcelain")[1].split("\n\n"):
        lines = block.splitlines()
        if lines:
            ref = next((x[18:] for x in lines if x.startswith("branch refs/heads/")), None)
            found.append((Path(lines[0][9:]), ref))
    return found


def git_dir(path):
    """The git folder of the worktree at `path`, or None where that is no longer a worktree: git would
    find none there, or the repository round it."""
    if not path.is_dir():
        return None
    code, out = git("rev-parse", "--path-format=absolute", "--show-toplevel", "--absolute-git-dir", cwd=path,
                    ok=(0, 128))
    lines = out.splitlines()
    return Path(lines[1]) if not code and len(lines) == 2 and Path(lines[0]).samefile(path) else None


def busy(path):
    """What stops a merge in the worktree at `path`, or None."""
    place = git_dir(path)
    if place is None:
        return "its worktree's folder is gone or broken: git worktree prune"
    for name in ("MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD", "rebase-merge", "rebase-apply", "BISECT_LOG"):
        if (place / name).exists():
            return f"{name} in its worktree"
    return "in use" if git("status", "--porcelain", cwd=path)[1].strip() else None


def rebasing():
    """The branches a worktree is rebasing: git lists that worktree as on no branch."""
    found = set()
    for path, ref in worktrees():
        place = git_dir(path) if ref is None else None
        if place:
            for kind in ("rebase-merge", "rebase-apply"):
                name = place / kind / "head-name"
                if name.is_file():
                    found.add(name.read_text(encoding="utf-8").strip().removeprefix("refs/heads/"))
    return found


def read_changelog(commit):
    """CHANGELOG.md's lines at `commit` (none if it has no such file)."""
    return git("show", f"{commit}:CHANGELOG.md", ok=(0, 128))[1].splitlines()


def unreleased(lines):
    """The lines under `## [Unreleased]` as {heading: [entry, ...]}, and the rest of the file's lines."""
    inside, heading, entries, rest = False, "", {}, []
    for line in lines:
        if line.startswith("## "):
            inside = "[Unreleased]" in line
            rest.append(line)
        elif not inside:
            rest.append(line)
        elif line.startswith("###"):
            heading = line.strip()
            entries.setdefault(heading, [])
        elif line.strip():
            entries.setdefault(heading, []).append(line)
    return entries, rest


def joined_changelog(base, main, branch):
    """main's CHANGELOG.md with the branch's own new lines under `## [Unreleased]`, or None where the
    branch did more to the file than add entries there (a person has to look at that)."""
    (old, old_rest), (new, new_rest), (top, _) = unreleased(base), unreleased(branch), unreleased(main)
    was = {e for es in old.values() for e in es}
    now = [e for es in new.values() for e in es]
    if old_rest != new_rest or was - set(now) or sum("[Unreleased]" in x for x in main if x.startswith("## ")) != 1:
        return None
    have = set(main)
    for heading, es in new.items():
        mine = [e for e in es if e not in was and e not in have]
        if any(not e.startswith("- ") for e in mine) or (mine and heading not in HEADINGS):
            return None
        if mine:
            top.setdefault(heading, []).extend(mine)
    if set(top) - set(HEADINGS):
        return None
    block = [""]
    for heading in HEADINGS:
        if top.get(heading):
            block += [heading, "", *top[heading], ""]
    start = next(i for i, x in enumerate(main) if x.startswith("## ") and "[Unreleased]" in x)
    end = next((i for i in range(start + 1, len(main)) if main[i].startswith("## ")), len(main))
    return main[:start + 1] + block + main[end:]


def with_changelog(tree, lines):
    """`tree` with CHANGELOG.md made of `lines`, as a new tree. The worktrees' indexes aren't touched."""
    blob = git("hash-object", "-w", "--stdin", stdin=("\n".join(lines) + "\n").encode("utf-8"))[1].strip()
    with tempfile.TemporaryDirectory() as folder:
        env = {"GIT_INDEX_FILE": str(Path(folder) / "index")}
        git("read-tree", tree, env=env)
        git("update-index", "--cacheinfo", f"100644,{blob},CHANGELOG.md", env=env)
        return git("write-tree", env=env)[1].strip()


def state(branch, main, trees, rebased):
    """What merging the commit `main` into `branch` would do. The commits are kept, for `merge` to use."""
    old = git("rev-parse", f"refs/heads/{branch}")[1].strip()
    behind, ahead = (int(n) for n in git("rev-list", "--left-right", "--count", f"{main}...{old}")[1].split())
    path = trees.get(branch)
    s = {"branch": branch, "old": old, "main": main, "behind": behind, "ahead": ahead, "path": path, "tree": None,
         "what": "up to date", "notes": [], "busy": "being rebased" if branch in rebased else path and busy(path)}
    if not behind:
        return s
    code, out = git("merge-tree", "--write-tree", "--name-only", old, main, ok=(0, 1))
    # the tree and the files in conflict, an empty line, then git's messages
    listed, _, messages = out.partition("\n\n")
    tree, *files = listed.splitlines()
    # some conflicts, of folders, name no file above
    files = [f for f in files if f]
    files += [m for m in messages.splitlines()
              if code and m.startswith("CONFLICT") and not any(m.endswith(f" in {f}") for f in files)]
    if code and files != ["CHANGELOG.md"]:
        s["what"], s["notes"] = "conflict", files
        return s
    base = read_changelog(git("merge-base", main, old)[1].strip())
    theirs, mine = read_changelog(main), read_changelog(old)
    kept = {e for es in unreleased(read_changelog(tree))[0].values() for e in es}
    own = {e for es in unreleased(mine)[0].values() for e in es} - set(base) - set(theirs)
    if not code and own <= kept:
        s["what"], s["tree"] = "clean", tree
        return s
    lines = joined_changelog(base, theirs, mine)
    if lines is None:
        s["what"], s["notes"] = "conflict", ["CHANGELOG.md"]
    else:
        s["what"], s["tree"] = "changelog", with_changelog(tree, lines)
        s["notes"] = [f"Unreleased: {x}" for x in lines if x.startswith("- ") and x not in theirs]
    return s


def show(states):
    """Prints the list, the branches that need work first."""
    order = {"conflict": 0, "changelog": 1, "clean": 2, "up to date": 3}
    width = max((len(s["branch"]) for s in states), default=0)
    for s in sorted(states, key=lambda s: (order[s["what"]], s["branch"])):
        print(f"{s['branch']:<{width}}  behind {s['behind']:>3}  ahead {s['ahead']:>3}  {s['what']}"
              + (f"  ({s['busy']})" if s["busy"] else ""))
        for n in s["notes"]:
            print(f"    {n[:140]}")
    count = {k: sum(s["what"] == k for s in states) for k in order}
    print(", ".join(f"{n} {k}" for k, n in count.items() if n) or "no working branches")


def merge_one(s):
    """Moves the branch to a merge of the two commits `state` looked at, or raises GitError."""
    name, old = s["branch"], s["old"]
    new = git("commit-tree", s["tree"], "-p", old, "-p", s["main"], "-m", f"Merge {MAIN} into {name}", "-m",
              TRAILER)[1].strip()
    if s["path"]:
        if busy(s["path"]):
            raise GitError(f"its worktree changed meanwhile: {busy(s['path'])}")
        here = (git("symbolic-ref", "--quiet", "HEAD", cwd=s["path"], ok=(0, 1))[1].strip(),
                git("rev-parse", "HEAD", cwd=s["path"])[1].strip())
        if here != (f"refs/heads/{name}", old):
            raise GitError("its worktree changed meanwhile")
        # only a fast-forward: it moves the files with the branch and never leaves a merge in progress. It can
        # stop half-way where another program holds a file open: the branch stays, some new files are there
        try:
            git("merge", "--ff-only", "--quiet", new, cwd=s["path"])
        except GitError as e:
            rest = git("status", "--porcelain", cwd=s["path"])[1].split("\n")
            rest = ", ".join(x for x in rest if x)
            raise GitError(f"{e}; left in its worktree: {rest or 'nothing'}") from e
    else:
        # fetch, not update-ref: it refuses a branch that is checked out, being rebased or has moved on
        git("fetch", "--no-write-fetch-head", ".", f"{new}:refs/heads/{name}")


def merge(states):
    """Merges main into the branches that allow it and returns (merged, left behind)."""
    done, left = [], []
    for s in states:
        if s["what"] == "up to date":
            continue
        if s["tree"] is None or s["busy"]:
            left.append(s)
            continue
        try:
            merge_one(s)
            done.append(s["branch"])
        except GitError as e:
            s["notes"] = [*s["notes"], f"not merged: {' '.join(str(e).split())}"]
            left.append(s)
    return done, left


def build_and_test(slot, names):
    """Builds and tests each branch in `slot`, through tools/heavy.py; returns the ones that failed."""
    import heavy  # beside this script, and for Windows only: the other commands do without it
    root = Path(git("rev-parse", "--path-format=absolute", "--git-common-dir")[1].strip()).parent
    tree, logs = root / f".claude/worktrees/branches-test-{slot}", Path(tempfile.gettempdir()) / "bf-branches"
    if not re.fullmatch(r"bf_slot[1-5]", slot):
        sys.exit(f"no build slot {slot}: bf_slot1 ... bf_slot5")
    number = slot[-1]
    heavy.slot_folder(number)  # which ends the program if there is none
    # however this script ends, what it started ends with it, and the slot is free again
    heavy.confine()
    with heavy.locked():
        owner = heavy.slot_owner(number)
        if owner:
            sys.exit(f"{slot} is taken by {owner}: name a free one (python tools/heavy.py status lists those taken)")
        tree.mkdir(parents=True, exist_ok=True)
        heavy.take_slot(number, tree, os.getpid())
    logs.mkdir(exist_ok=True)
    if not any(tree.iterdir()):
        git("worktree", "add", "--detach", str(tree), MAIN, cwd=root)
    # a folder left behind by a removed worktree would have git act on the repository round it
    top = Path(git("rev-parse", "--path-format=absolute", "--show-toplevel", cwd=tree)[1].strip())
    if not top.samefile(tree):
        sys.exit(f"{tree} isn't a worktree: remove the folder")
    if busy(tree):
        sys.exit(f"{tree}: {busy(tree)}")
    # --slot gives the run the slot's environment and the limits
    launcher = [sys.executable, heavy.__file__, "--slot", number, "--"]
    env = os.environ | {"BF_MUTE": "1", "CARGO_TERM_COLOR": "never"}
    failed = []
    for name in names:
        commit = git("rev-parse", f"refs/heads/{name}")[1].strip()
        git("checkout", "--quiet", "--detach", commit, cwd=tree)
        # a slot another tree used last can hand back that tree's library as fresh (CLAUDE.md, "Building")
        (tree / "viewer/src/lib.rs").touch()
        # ... and its build script's output, an exe without the manifest of its own branch (#1058)
        (tree / "viewer/build.rs").touch()
        log, good = logs / f"{slot}-{name.replace('/', '-')}.log", True
        with open(log, "w", encoding="utf-8") as f:
            for args in (["build", "--bins"], ["test", "--no-fail-fast", "--lib", "--bin", "bf_play"]):
                good = good and subprocess.run([*launcher, "cargo", *args, "--locked"], cwd=tree / "viewer", env=env,
                                               stdout=f, stderr=subprocess.STDOUT).returncode == 0
        text = log.read_text(encoding="utf-8", errors="replace").splitlines()
        warnings = sum(line.startswith("warning") for line in text)
        results = [line for line in text if line.startswith("test result:")]
        good = good and not warnings and len(results) == 2
        print(f"{name} {commit[:8]}: {'pass' if good else 'FAIL'}, {warnings} warnings, {log}", flush=True)
        for line in results:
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
    # git names files from the folder it runs in
    os.chdir(git("rev-parse", "--path-format=absolute", "--show-toplevel")[1].strip())
    everything = working_branches()
    names = known(a.branch, everything) or everything
    if a.command == "test":
        sys.exit(bool(build_and_test(a.slot, names)))
    if a.command == "merge":
        if bool(a.branch) == a.all:
            p.error("merge: name the branches, or give --all")
        known(a.skip, everything)
        out = [n for n in names if n in a.skip or (a.all and n.startswith("release/"))]
        names = [n for n in names if n not in out]
        if out:
            print("left out: " + " ".join(out))
    tip = git("rev-parse", f"refs/heads/{MAIN}")[1].strip()
    trees, rebased = {ref: path for path, ref in worktrees() if ref}, rebasing()
    states = [state(n, tip, trees, rebased) for n in names]
    if a.command == "check":
        show(states)
        sys.exit(any(s["behind"] for s in states))
    done, left = merge(states)
    print("merged, now build and test: " + (" ".join(done) or "none"))
    for s in states:
        if s["branch"] in done and s["notes"]:
            print(f"{s['branch']}: under Unreleased now; drop what {MAIN} released in other words")
            for n in s["notes"]:
                print(f"    {n[:140]}")
    if left:
        print("left behind:")
        show(left)
    sys.exit(bool(left))


if __name__ == "__main__":
    try:
        main()
    except GitError as e:
        sys.exit(str(e))
