#!/usr/bin/env python3
"""test_guard_branches.py - feeds the guard of the branch rules commands in the forms agents use: those it must block,
and those of a normal ticket, which must pass. It never runs them. They are about a throwaway repository with a space
in its path, which has a copy of the hooks:  python .claude/hooks/test_guard_branches.py
"""
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
TMP = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
TOP = Path(TMP.name).resolve()
REPO = TOP / "the repo"
# the repository's worktrees and their branches
TREES = {"main": REPO, "ticket": TOP / "a tïcket", "release": TOP / "release", "preview": TOP / "preview",
         "fresh": TOP / "fresh agent", "late": TOP / "late agent"}
os.environ["BF_HEAVY_DIR"] = str(TOP / "slots/heavy")
os.environ |= {f"GIT_{who}_{what}": "test" for who in ("AUTHOR", "COMMITTER") for what in ("NAME", "EMAIL")}
os.environ.pop("CARGO_TARGET_DIR", None)


def git(tree, line):
    """Runs a git command that the test needs for its repository, and returns what it prints."""
    return subprocess.run(["git", "-C", str(TREES[tree]), *shlex.split(line)], check=True, capture_output=True,
                          encoding="utf-8").stdout


def write(tree, name, text="x"):
    """Writes a file of the repository."""
    file = TREES[tree] / name
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(text)


def commit(tree, name):
    """Commits a file to the worktree's branch."""
    write(tree, name, name + time.strftime("%S"))
    git(tree, f"add {name}")
    git(tree, f"commit -q -m {name}")


def add_tree(name, branch):
    """Gives the repository another worktree."""
    subprocess.run(["git", "-C", str(REPO), "worktree", "add", "-q", str(TREES[name]), branch], check=True)


def build():
    """Makes the repository: a release and a preview with two features in it, and branches that took the preview in."""
    REPO.mkdir()
    subprocess.run(["git", "init", "-q", "-b", "main", str(REPO)], check=True)
    shutil.copytree(HERE, REPO / ".claude/hooks", ignore=shutil.ignore_patterns("__pycache__"))
    (REPO / "tools").mkdir()
    shutil.copy(HERE.parents[1] / "tools/heavy.py", REPO / "tools")
    write("main", ".gitignore", "todo/\n__pycache__/\n")
    write("main", "viewer/src/lib.rs")
    write("main", "viewer/docs/play.md")
    git("main", "add .")
    git("main", "commit -q -m start")
    for name in ("feature/done", "feature/open", "feature/other", "feature/third", "release/v0.2.3",
                 "chore/unreleased-preview", "worktree-agent-1"):
        git("main", f"branch {name}")
    for name, branch in {"ticket": "feature/open", "release": "release/v0.2.3", "preview": "chore/unreleased-preview",
                         "fresh": "worktree-agent-1"}.items():
        add_tree(name, branch)
    commit("ticket", "viewer/src/open.rs")
    for name in "other", "third":
        git("preview", f"switch -q feature/{name}")
        commit("preview", f"viewer/src/{name}.rs")
    # the preview moves up to the release first, so a merge of the release's is on its line
    git("release", "merge -q --no-ff -m 'Merge feature/open: the preview pane' feature/open")
    git("preview", "switch -q chore/unreleased-preview")
    git("preview", "merge -q --ff-only release/v0.2.3")
    # its own merges: one made on it, and one made on a tmp/ branch that it moves up to
    git("preview", "merge -q --no-ff -m Other feature/other")
    git("main", "branch feature/started-early chore/unreleased-preview")
    git("preview", "switch -q -c tmp/preview-new")
    git("preview", "merge -q --no-ff -m 'Merge feature/third into tmp/preview-new' feature/third")
    git("preview", "switch -q chore/unreleased-preview")
    git("preview", "merge -q --ff-only tmp/preview-new")
    for name in "feature/started-late", "worktree-agent-2":
        git("main", f"branch {name} chore/unreleased-preview")
    add_tree("late", "worktree-agent-2")
    git("preview", "switch -q -c feature/took-it main")
    git("preview", "merge -q --no-ff -m Mixed chore/unreleased-preview")
    git("preview", "switch -q chore/unreleased-preview")
    git("main", "tag v0.2.2")
    git("main", "tag v0.2.3")
    write("main", "todo/release-yes.md", '# The yes\n\n- **v0.2.2**: yes, 2027-01-01, "go"\nv0.2.3: not yet\n')
    (TOP / "slots/heavy").mkdir(parents=True)
    for n, owner in (1, "ticket"), (2, "fresh"):
        (TOP / f"slots/bf_slot{n}").mkdir()
        (TOP / f"slots/heavy/slot{n}.txt").write_text(str(TREES[owner]), "utf-8")


build()
sys.path.insert(0, str(REPO / ".claude/hooks"))
import guard_branches  # noqa: E402  (the repository's copy)

SLOTS = (TOP / "slots").as_posix()
# What must be blocked: in which worktree, the command, and a part of the reason
BLOCKED = (
    ("main", "git push origin chore/unreleased-preview", "stay on this PC"),
    ("main", "git push -u origin tmp/preview-new", "stay on this PC"),
    ("main", "git push origin feature/open tmp/preview-new:feature/new", "stay on this PC"),
    ("preview", "git push", "stay on this PC"),
    ("preview", "git push origin HEAD", "stay on this PC"),
    ("main", "git push --all", "--all pushes them too"),
    ("main", "git push --mirror origin", "--mirror pushes them too"),
    ("main", "git push origin 'refs/heads/*:refs/heads/*'", "stay on this PC"),
    ("main", "git push origin feature/took-it", "has the preview in it"),
    ("main", "git push --set-upstream origin feature/started-late", "has the preview in it"),
    ("late", "git push -u origin HEAD:feature/late", "has the preview in it"),
    ("ticket", "git merge chore/unreleased-preview", "Changes go one way"),
    ("release", "git merge --no-ff -m 'Merge the preview' chore/unreleased-preview", "Changes go one way"),
    ("release", "git merge feature/took-it", "feature/took-it (which has the preview in it)"),
    ("late", "git merge chore/unreleased-preview", "into worktree-agent-2"),
    ("ticket", "git pull . chore/unreleased-preview", "Changes go one way"),
    ("ticket", "git rebase chore/unreleased-preview", "Changes go one way"),
    ("ticket", "git reset --hard chore/unreleased-preview", "Changes go one way"),
    ("main", "git switch -c feature/new chore/unreleased-preview", "No branch starts from the preview"),
    ("main", "git checkout -b feature/new chore/unreleased-preview", "No branch starts from the preview"),
    ("preview", "git switch -c feature/new", "No branch starts from the preview"),
    ("preview", "git checkout -q -b bugfix/new", "No branch starts from the preview"),
    ("main", "git branch feature/new chore/unreleased-preview", "No branch starts from the preview"),
    ("main", "git branch -f feature/open tmp/preview-new", "No branch starts from the preview"),
    ("late", "git branch -m feature/new", "worktree-agent-2 (which has the preview in it)"),
    ("main", "git worktree add ../new -b feature/new chore/unreleased-preview", "No branch starts from the preview"),
    ("preview", "git worktree add ../new", "No branch starts from the preview"),
    ("main", "git branch -D feature/done", "git branch -D deletes"),
    ("ticket", "git branch -q --delete --force feature/done", "git branch -D deletes"),
    ("main", "git branch -df feature/done", "git branch -D deletes"),
    ("main", "git push --force origin main", "A forced push to main"),
    ("main", "git push --force origin main", "revert it on a hotfix/<name> branch"),
    ("main", "git push -f", "A forced push to main"),
    ("main", "git push origin +main", "A forced push to main"),
    ("release", "git push origin release/v0.2.3 --force-with-lease", "A forced push to release/v0.2.3"),
    ("release", "git push -f origin release/v0.2.3", "revert it on top (git revert)"),
    ("ticket", "git push --force origin HEAD:refs/heads/release/v0.2.3", "A forced push to release/v0.2.3"),
    ("ticket", "git stash", "The stash is shared"),
    ("ticket", "git stash pop", "The stash is shared"),
    ("ticket", "git stash -u", "The stash is shared"),
    ("ticket", "git stash push --include-untracked", "The stash is shared"),
    ("ticket", "git stash -- viewer/src/open.rs", "The stash is shared"),
    ("ticket", "git stash push -- viewer/src/open.rs", "The stash is shared"),
    ("ticket", "git stash save", "The stash is shared"),
    ("ticket", "git stash apply", "The stash is shared"),
    ("ticket", "git stash apply --index", "The stash is shared"),
    ("ticket", "git stash drop", "The stash is shared"),
    ("ticket", "git stash clear", "The stash is shared"),
    ("main", "git push origin v0.2.3", "the product owner's yes to it isn't noted"),
    ("main", "git push origin refs/tags/v0.2.3", "the product owner's yes to it isn't noted"),
    ("main", "git push origin tag v0.2.3", "the product owner's yes to it isn't noted"),
    ("main", "git push origin main v0.2.3", "the product owner's yes to it isn't noted"),
    ("main", "git push --tags", "--tags pushes every one"),
    ("main", "git push --follow-tags origin main", "--follow-tags pushes every one"),
    ("main", "git cherry-pick feature/open", "viewer/src/open.rs straight on it"),
    ("main", "git revert feature/open", "hotfix/<name> for what can't wait"),
    ("ticket", "cargo build --bins --target-dir " + SLOTS + "/bf_slot2", "Build slot 2 is taken"),
    ("ticket", "python tools/heavy.py --slot 2 -- cargo build --bins", "Build slot 2 is taken"),
)
# What must pass: the commands of a normal ticket, and others that only look like a blocked one
PASSES = (
    # the developer
    ("fresh", "git branch -m feature/new-thing"),
    ("ticket", "git status --short"),
    ("ticket", "git add viewer/src/open.rs viewer/docs/play.md"),
    ("ticket", "git commit -am 'Fix it, without git push --force origin main or a git stash'"),
    ("ticket", "git commit --amend --no-edit"),
    ("ticket", "git push -u origin feature/open"),
    ("ticket", "git push"),
    ("ticket", "git push origin HEAD"),
    ("ticket", "git push --force-with-lease origin feature/open"),
    ("ticket", "git merge main"),
    ("ticket", "git merge --abort"),
    ("ticket", "git pull origin main"),
    ("ticket", "git rebase main"),
    ("preview", "git rebase --onto main chore/unreleased-preview feature/started-late"),
    ("ticket", "git reset --hard HEAD~1"),
    ("ticket", "git reset -- viewer/src/open.rs"),
    ("ticket", "git checkout chore/unreleased-preview -- viewer/src/other.rs"),
    ("ticket", "git log --oneline chore/unreleased-preview..HEAD"),
    ("ticket", "git stash push -u -m 't1072 dev'"),
    ("ticket", "git stash -m 't1072 dev' -- viewer/src/open.rs"),
    ("ticket", "git stash save 't1072 dev'"),
    ("ticket", "git stash show -p"),
    ("ticket", "git stash list --format='%H %gs'"),
    ("ticket", "git stash apply --index 1a2b3c4"),
    ("ticket", "git stash drop 'stash@{1}'"),
    ("ticket", "git stash pop 'stash@{1}'"),
    ("ticket", "git stash --help"),
    ("ticket", "cargo build --bins --target-dir " + SLOTS + "/bf_slot1"),
    ("ticket", "cargo --version --target-dir " + SLOTS + "/bf_slot2"),
    ("ticket", "python tools/heavy.py --slot 1 -- cargo build --bins"),
    ("ticket", "python tools/heavy.py status"),
    # the lead: a fix into the release, the preview, the release out
    ("main", "git switch -c release/v0.2.4 main"),
    ("main", "git checkout -b bugfix/new main"),
    ("main", "git worktree add ../new -b feature/new main"),
    ("main", "git worktree add --detach ../new chore/unreleased-preview"),
    ("main", "git worktree add ../new feature/took-it"),
    ("preview", "git worktree add ../worktree-agent-1"),
    ("late", "git merge feature/took-it"),
    ("release", "git merge --no-ff -m 'Merge feature/done' feature/done"),
    ("release", "git push origin release/v0.2.3"),
    ("preview", "git merge --no-ff feature/took-it"),
    ("preview", "git merge --ff-only tmp/preview-new"),
    ("preview", "git reset --hard tmp/preview-new"),
    ("main", "git branch -f chore/unreleased-preview main"),
    ("main", "git switch -C chore/unreleased-preview main"),
    ("main", "git merge --no-ff -m 'Merge release/v0.2.3' release/v0.2.3"),
    ("main", "git commit --dry-run"),
    ("main", "git push origin main"),
    ("main", "git tag -a v0.2.3 -m 'v0.2.3'"),
    ("main", "git push origin v0.2.2"),
    ("main", "git push --dry-run origin v0.2.3"),
    ("main", "git push origin --delete feature/done tmp/preview-new"),
    ("main", "git push origin :tmp/preview-new"),
    ("main", "git push ../bare.git chore/unreleased-preview"),
    ("main", "git branch -d feature/done"),
    ("preview", "git branch -d feature/other"),
    ("preview", "git branch --list 'tmp/*'"),
    ("main", "git branch --merged chore/unreleased-preview"),
    ("main", "git branch -a --contains HEAD"),
    ("main", "git worktree remove --force '../a ticket'"),
    ("main", "git fetch --prune origin"),
    ("main", "gh pr list --search 'git push --force origin main'"),
    ("main", "grep -rn 'git stash pop' CLAUDE.md"),
    ("main", "echo git push --force origin main"),
)


def forms(tree, command):
    """A command in the forms in use, each as (tool, the line, the folder the tool starts in)."""
    folder = TREES[tree]
    yield "Bash", command, folder
    yield "PowerShell", command, folder
    yield "Bash", f'cd "{folder.as_posix()}" && git status --short; {command} 2>&1 | tail -3', TOP
    yield "Bash", f"# a comment: don't\necho start\n{command}\necho done", folder
    yield "Bash", f"if [ -d viewer ]; then\n  (GIT_PAGER=cat {command} > out.txt) || exit 1\nfi", folder
    yield "PowerShell", f"Set-Location '{folder}'; $out = {command} 2>&1\nWrite-Output \"$out\"", TOP
    yield "Bash", f"bash -c \"cd '{folder.as_posix()}'; {command}\"", TOP
    if command.startswith("git ") and "cd " not in command:
        def each(program):
            """The command with each of its `git`s written in another way."""
            return re.sub("(^|&& |; )git ", lambda m: f"{m[1]}{program} ", command)
        yield "Bash", each(f'git -C "{folder.as_posix()}" --no-pager'), TOP
        yield "Bash", f"T='{folder.as_posix()}'; " + each('git -C "$T"') + " && echo ok", TOP
        yield "PowerShell", each(f'& "C:\\Program Files\\Git\\cmd\\git.exe" -C "{folder}"'), TOP


class Rules(unittest.TestCase):
    """The commands above, and some that need a setting of their own."""

    def setUp(self):
        guard_branches.git.cache_clear()

    def blocked(self, tool, line, folder):
        """The reasons for which a line is blocked, as one text."""
        return "\n".join(guard_branches.reasons(line, tool == "PowerShell", str(folder)))

    def test_what_is_against_a_rule_is_blocked_with_its_reason(self):
        for tree, command, reason in BLOCKED:
            for tool, line, folder in forms(tree, command):
                with self.subTest(line, tool=tool):
                    text = self.blocked(tool, line, folder)
                    self.assertIn(reason, text)
                    self.assertIn('Blocked (CLAUDE.md, "', text)

    def test_the_commands_of_a_normal_ticket_pass(self):
        for tree, command in PASSES:
            for tool, line, folder in forms(tree, command):
                with self.subTest(line, tool=tool):
                    self.assertEqual(self.blocked(tool, line, folder), "")

    def test_code_on_main(self):
        def check(refused, passes):
            """What the worktree of main holds right now, committed by these lines."""
            guard_branches.git.cache_clear()
            for command in refused:
                for tool, line, folder in forms("main", command):
                    with self.subTest(line, tool=tool):
                        self.assertIn("straight on it", self.blocked(tool, line, folder))
            for command in passes:
                with self.subTest(command):
                    self.assertEqual(self.blocked("Bash", command, REPO), "")

        write("main", "viewer/src/lib.rs", "changed")
        write("main", "viewer/src/new.rs")
        write("main", "viewer/docs/play.md", "changed")
        write("main", "tools/new.py")
        try:
            check(("git commit -am 'Fix'", "git add -A && git commit -m 'Fix'", "git commit -m x -- viewer",
                   "git add viewer/src/new.rs; git commit -m x", "git commit -m x viewer/src/lib.rs",
                   "cd viewer && git add src && git commit -m x", "git add -u && git commit -m x",
                   "git add viewer/src/new.rs && git commit -m x viewer/src/new.rs",
                   "git add viewer/src/new.rs && git commit -i -m x viewer/docs"),
                  ("git add tools/new.py viewer/docs && git commit -m 'Docs'", "git commit -m x",
                   "git commit -m Docs viewer/docs/play.md", "git add -A && git commit -m Docs -- viewer/docs tools",
                   "git add -u viewer/docs && git commit -m Docs", "git add -n . && git commit -m x",
                   "git switch -c feature/new && git add -A && git commit -m x",
                   "git switch --detach main && git add -A && git commit -m x",
                   "git add -A && git switch ticket-branch-from-elsewhere && git commit -m x"))
            # the only code is a file git doesn't know: no commit takes that along before it is added
            git("main", "checkout -- viewer/src/lib.rs")
            check(("git add viewer && git commit -m x", "git add . && git commit -m x"),
                  ("git commit -am Docs", "git commit -m Docs viewer", "git add -u && git commit -m Docs",
                   "git add --update viewer && git commit -m Docs"))
            git("main", "add viewer/src/new.rs")
            check(("git commit -m x", "git commit --include -m x viewer/docs"),
                  ("git commit -m Docs viewer/docs/play.md",))
            # code that moves out of viewer/ goes too
            git("main", "reset -q --hard")
            git("main", "mv viewer/src/lib.rs tools/lib.rs")
            check(("git commit -m 'Move a file'",), ("git commit -m x tools/heavy.py",))
            # a merge that waits for its commit
            (REPO / ".git/MERGE_HEAD").write_text("")
            check((), ("git commit -m 'Merge release/v0.2.3'",))
        finally:
            (REPO / ".git/MERGE_HEAD").unlink(missing_ok=True)
            git("main", "reset -q --hard")
            git("main", "clean -fdq viewer tools")

    def test_the_preview_is_known_by_its_merges(self):
        """By the preview's log, and without it (the branch has another name for a moment) by what they say."""
        early, late = "git push origin feature/started-early", "git push origin feature/started-late"
        self.assertIn("has the preview in it", self.blocked("Bash", early, REPO))
        git("main", "branch -m chore/unreleased-preview chore/elsewhere")
        try:
            guard_branches.git.cache_clear()
            self.assertIn("has the preview in it", self.blocked("Bash", late, REPO))
            self.assertEqual(self.blocked("Bash", early, REPO), "")
        finally:
            git("main", "branch -m chore/elsewhere chore/unreleased-preview")

    def test_a_line_is_followed(self):
        for line, reason in {
                "git switch release/v0.2.3 && git merge chore/unreleased-preview": "into release/v0.2.3",
                "git switch -c feature/new main; git merge tmp/preview-new": "into feature/new",
                "git checkout chore/unreleased-preview && git checkout -b feature/new": "feature/new would start from",
                "for b in feature/open feature/took-it; do git push origin $b; done": "feature/took-it has the preview",
                "B=tmp/preview-new; git push origin \"$B\"": "pushes tmp/preview-new",
                "git switch chore/unreleased-preview; git push origin $(git branch --show-current)": "stay on this PC",
        }.items():
            with self.subTest(line):
                self.assertIn(reason, self.blocked("Bash", line, REPO))
        for line in ("git switch chore/unreleased-preview && git merge feature/took-it",
                     "git switch -c feature/new main && git push -u origin HEAD",
                     "git switch \"$SOMEWHERE\" && git merge chore/unreleased-preview",
                     "cd \"$SOMEWHERE\" && git stash", "git push origin \"$BRANCH\""):
            with self.subTest(line):
                self.assertEqual(self.blocked("Bash", line, REPO), "")

    def test_text_is_no_command(self):
        text = "Don't git stash pop\n\ngit push --force origin main\ngit branch -D x"
        for line in (f"git commit -F - <<'EOF'\n{text}\nEOF", f'git commit -m "$(cat <<\'EOF\'\n{text}\nEOF\n)"',
                     f"cat > notes.md <<END\n{text}\nEND", f"gh issue comment 1 --body '{text.replace(chr(39), '')}'"):
            with self.subTest(line):
                self.assertEqual(self.blocked("Bash", line, TREES["ticket"]), "")
        self.assertEqual(self.blocked("PowerShell", f"git commit -m @'\n{text}\n'@", TREES["ticket"]), "")

    def test_a_slot_in_the_environment(self):
        for tool, line in (("Bash", f"cd viewer && CARGO_TARGET_DIR={SLOTS}/bf_slot2 CARGO_INCREMENTAL=0 cargo build"),
                           ("Bash", f'export CARGO_TARGET_DIR="{SLOTS}/bf_slot2/"; cargo test --lib'),
                           ("Bash", f"CARGO_TARGET_DIR={SLOTS}/bf_slot2 python tools/heavy.py -- cargo build"),
                           ("PowerShell", f"$env:CARGO_TARGET_DIR = '{SLOTS}/bf_slot2'; cd viewer; cargo build")):
            with self.subTest(line):
                self.assertIn('tools/heavy.py" take 2', self.blocked(tool, line, TREES["ticket"]))
                self.assertEqual(self.blocked(tool, line, TREES["fresh"]), "")
                self.assertEqual(self.blocked(tool, line, TOP), "")

    def test_the_yes_to_a_release(self):
        notes, before = REPO / "todo/release-yes.md", (REPO / "todo/release-yes.md").read_bytes()
        try:
            for text, passes in {"v0.2.3: yes, 2027-01-05, go ahead": True, "- v0.2.3 - Yes (today)": True,
                                 "v0.2.33: yes": False, "v0.2.3: no, not yes yet": False, "": False}.items():
                for code in "utf-8", "utf-16":
                    notes.write_bytes(text.encode(code))
                    with self.subTest(text, code=code):
                        self.assertEqual(not self.blocked("Bash", "git push origin v0.2.3", TREES["release"]), passes)
        finally:
            notes.write_bytes(before)

    def test_another_repository_is_its_own(self):
        other = TREES["other"] = TOP / "other"
        subprocess.run(["git", "init", "-q", "-b", "main", str(other)], check=True)
        git("other", "commit -q --allow-empty -m start")
        for line in "git stash", "git push --force origin main", "git branch -D x":
            self.assertEqual(self.blocked("Bash", line, other), "")


class Hook(unittest.TestCase):
    """The hook as Claude Code starts it."""

    def hook(self, payload, root=REPO):
        """Its exit code, its words and the time it took, started by the line in settings.json."""
        groups = json.loads((HERE.parent / "settings.json").read_text("utf-8"))["hooks"]["PreToolUse"]
        line, = (h["command"] for g in groups for h in g["hooks"] if "guard_branches" in h["command"])
        start = time.monotonic()
        r = subprocess.run([shutil.which("bash"), "-c", line], input=payload, capture_output=True, encoding="utf-8",
                           env=os.environ | {"CLAUDE_PROJECT_DIR": str(root)})
        return r.returncode, r.stderr, time.monotonic() - start

    @staticmethod
    def payload(command, tool="Bash"):
        """What Claude Code sends for a command, in UTF-8."""
        return json.dumps({"tool_name": tool, "tool_input": {"command": command}, "cwd": str(TREES["ticket"])},
                          ensure_ascii=False)

    def test_exit_codes_and_time(self):
        longest = 0
        for command, code in {"git push origin feature/took-it": 2, "git push origin feature/open": 0, "git stash": 2,
                              "git commit -m x": 0, "cargo build": 0, "ls": 0}.items():
            found, words, seconds = self.hook(self.payload(command))
            self.assertEqual((found, bool(words.strip())), (code, code == 2), command)
            longest = max(longest, seconds)
        self.assertEqual(self.hook(self.payload("$out = git stash", "PowerShell"))[0], 2)
        print(f"the hook took {longest:.2f} s at most", file=sys.stderr)
        self.assertLess(longest, 5)  # far more than it needs: the PC may be busy

    def test_it_lets_a_command_through_if_it_fails(self):
        """Claude Code runs the command on any exit code but 2, and says that the hook failed on any but 0."""
        stash = self.payload("git stash")
        self.assertEqual(self.hook(stash)[0], 2)
        for broken, code in {"": 1, "{": 1, "[1]": 1, '{"tool_input": 3}': 1, "{}": 0}.items():
            self.assertEqual(self.hook(broken)[0], code, broken)
        with tempfile.TemporaryDirectory() as folder:
            self.assertEqual(self.hook(stash, folder)[0], 0)  # a checkout without the hook
            # without the rest of it
            shutil.copytree(HERE, Path(folder) / ".claude/hooks")
            (Path(folder) / ".claude/hooks/shell_commands.py").unlink()
            self.assertEqual(self.hook(stash, folder)[0], 1)


if __name__ == "__main__":
    unittest.main()
