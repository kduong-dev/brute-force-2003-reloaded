"""PreToolUse guard: the branch rules and the build slots (CLAUDE.md, "Branches" and "Building and running").

It blocks a command that slips against them, and says which rule it is and what to do instead:
- a commit of code (viewer/, but for its docs/) straight on main. Merges go on;
- a push of the preview, of tmp/*, or of a branch that has the preview in it;
- merging the preview into another branch, or starting a branch from it;
- `git branch -D`, a forced push to main or a release branch, and a bare `git stash`, `pop` or `apply`;
- a push of a v* tag, which publishes the release, unless the product owner's yes is noted for that version (NOTES);
- building in a slot that another worktree has taken (tools/heavy.py).

It guards against slips, not against intent: a command inside a script passes, and so does one whose folder or branch
can't be made out. So does everything in another repository than this one.

Reads the hook payload (JSON) on stdin; exit 2 with the reasons on stderr blocks the call. An error in here ends it with
1: the command goes through, and Claude Code says that the hook failed. settings.json passes over the hook where the
file is missing, as python would exit with 2.
"""
import fnmatch
import functools
import json
import os
import re
import subprocess
import sys
from pathlib import Path

from shell_commands import commands, path, program

HERE = Path(__file__).resolve().parent
LAUNCHER = HERE.parents[1] / "tools/heavy.py"
MAIN, PREVIEW = "main", "chore/unreleased-preview"
# What is on GitHub's main already, for git to leave out (as a pattern, it is no error where there is none)
PUBLISHED = ("--not", f"--remotes=origin/[{MAIN[0]}]{MAIN[1:]}", "--")
# The merges made for the preview: "Merge feature/x into the unreleased preview: ...", or "... into tmp/preview-new"
# where the lead prepares a newer one. Others say nothing of it (Guard.has_preview)
FOR_PREVIEW = re.compile(rf"Merge [^:]* into (the [\w ]*preview|{PREVIEW}|tmp/\S*preview)", re.I)
# Where the lead notes the product owner's yes to a release, in the main checkout (todo/ is never committed): a line
# like "v0.2.3: yes, 2027-01-05, go ahead"
NOTES = "todo/release-yes.md"
# A $(...) that stands for the branch the worktree is on
CURRENT = re.compile(r"\$\(git (branch --show-current|rev-parse --abbrev-ref HEAD|symbolic-ref (-q )?--short HEAD)\)")
# The names of the files that differ, a moved one's old name too: it may have been code
NAMES = ("--name-only", "--no-renames")
# The options with which `git branch` lists, deletes or sets up branches, and makes none
NO_NEW = {"-a", "--all", "-r", "--remotes", "-l", "--list", "-d", "--delete", "-u", "--set-upstream-to", "--merged",
          "--unset-upstream", "--show-current", "--edit-description", "--contains", "--no-contains", "--no-merged",
          "--points-at"}


@functools.cache
def git(folder, *args):
    """What a git command that only reads prints in a folder, or "" if it fails."""
    r = subprocess.run(["git", "--no-optional-locks", "-C", folder, *args], capture_output=True, timeout=20)
    return r.stdout.decode("utf-8", "replace").rstrip("\n") if r.returncode == 0 else ""


def places(folder):
    """A folder's worktree, that one's git folder, the repository's (the main checkout's .git), and the branch that is
    out ("HEAD" for none), or four "". One call for all: it is starting git that takes the time."""
    found = git(folder, "rev-parse", "--path-format=absolute", "--show-toplevel", "--absolute-git-dir",
                "--git-common-dir", "--abbrev-ref", "HEAD")
    return found.split("\n") if found else ["", "", "", ""]


def repository():
    """This repository's git folder. The hook is in the main checkout, but for its tests."""
    own = HERE.parents[1] / ".git"
    return str(own) if own.is_dir() else places(str(HERE))[2]


def split(words, takes=""):
    """A git command's options as {name: its value, or True}, and its other words. `takes` names the options whose
    value is a word of its own."""
    words, takes, flags, rest = list(words), takes.split(), {}, []
    while words:
        word = words.pop(0)
        if word == "--":
            return flags, rest + words
        if word.startswith("--"):
            name, given, value = word.partition("=")
            if name in takes and not given:
                given, value = True, words.pop(0) if words else ""
            flags[name] = value if given else True
        elif word.startswith("-") and len(word) > 1:
            for i, letter in enumerate(word[1:], 2):
                flags["-" + letter] = True
                if "-" + letter in takes:
                    flags["-" + letter] = word[i:] or (words.pop(0) if words else "")
                    break
        else:
            rest.append(word)
    return flags, rest


class Guard:
    """Follows a line's commands: `git switch main && git merge x` merges into main. Each git_<command> method looks
    at one command of git's, in `tree` (the worktree) and `folder` (the folder in it)."""

    def __init__(self):
        self.reasons = []
        self.on = {}  # worktree: the branch an earlier command of the line put it on, "" for none or an unknown one
        self.starts = {}  # a branch an earlier command made: what it starts from
        self.added = {}  # worktree: what the line's `git add`s take, as `changed` wants it

    def refuse(self, rule, instead, section="Branches"):
        """Blocks the line: which rule it is against (and where CLAUDE.md has it), and what to do instead."""
        self.reasons.append(f'Blocked (CLAUDE.md, "{section}"). {rule}. {instead}.')

    def take(self, command):
        """Looks at one command."""
        if program(command.words[0]) != "git":
            return self.slot(command)
        words, folder = command.words[1:], command.folder
        while words and words[0].startswith("-"):
            if words[0] == "-C" and len(words) > 1:
                folder = path(words[1], folder)
            words = words[2 if words[0] in ("-C", "-c", "--git-dir", "--work-tree", "--namespace") else 1:]
        asks = {"-h", "--help"} & set(words)
        look = getattr(self, "git_" + words[0].replace("-", "_"), None) if words and not asks else None
        if look and folder and os.path.isdir(folder):
            self.folder, (self.tree, self.place, common, self.out) = folder, places(folder)
            if self.tree and os.path.samefile(common, repository()):
                look(words[1:])

    # What a name stands for

    def branch(self):
        """The branch the worktree is on by now, or "" for none."""
        return self.on.get(self.tree, "" if self.out == "HEAD" else self.out)

    def is_ref(self, ref):
        """Whether the repository has a ref."""
        return bool(git(self.tree, "rev-parse", "--verify", "--quiet", ref))

    def named(self, rev):
        """A revision, as a branch's name where it is one."""
        if rev in ("HEAD", "@") or CURRENT.fullmatch(rev):
            return self.branch() or "HEAD"
        if rev in ("-", "@{-1}"):
            return git(self.tree, "rev-parse", "--abbrev-ref", "@{-1}") or rev
        return re.sub(r"^(refs/)?heads/", "", rev)

    def has_preview(self, rev):
        """Whether a revision is the preview, or has it in its history: a merge made for it, or for one that a newer
        one has replaced. The merge says so, or else the preview's log says that it was made there."""
        rev = self.named(rev)
        rev = self.starts.get(rev, rev)
        if rev == PREVIEW:
            return True
        merges = git(self.tree, "log", "--merges", "--format=%H %s", rev, *PUBLISHED).splitlines()
        if not merges or any(FOR_PREVIEW.match(m[41:]) for m in merges):
            return bool(merges)
        log = git(self.tree, "log", "-g", "--format=%H %gs", f"refs/heads/{PREVIEW}").splitlines()
        there = re.compile(r"merge .*: Merge made|commit \((merge|amend)\)")
        return not {m[:40] for m in merges}.isdisjoint(x[:40] for x in log if there.match(x[41:]))

    def described(self, rev):
        """A revision that has the preview in it, in words."""
        rev = self.named(rev)
        return f"the preview ({PREVIEW})" if rev == PREVIEW else f"{rev} (which has the preview in it)"

    # The rules that several commands can be against

    def brings(self, rev):
        """Refuses to bring the preview into the branch the worktree is on. One that has it already may take another
        such branch, but not the preview itself."""
        if self.branch() not in ("", PREVIEW) and self.has_preview(rev) and (
                self.named(rev) == PREVIEW or not self.has_preview("HEAD")):
            self.refuse("Changes go one way, into the preview, and this brings "
                        f"{self.described(rev)} into {self.branch()}", f"Take {MAIN}, or the one branch you need")

    def begins(self, name, start, move=True):
        """A new branch: refused where it starts from the preview. With `move` the worktree is on it then."""
        start, bad = self.named(start), name != PREVIEW and self.has_preview(start)
        if bad:
            self.refuse(f"No branch starts from the preview, and {name} would start from {self.described(start)}",
                        f"Start from {MAIN} (git switch -c {name} {MAIN}), or from the branch of a feature it needs. "
                        "To prepare a new preview, work without a branch (git worktree add --detach <folder> "
                        f'{PREVIEW}), and word its merges "Merge <branch> into the preview"')
        if name != PREVIEW:
            self.starts[name] = self.starts.get(start, start)
        if move:
            self.on[self.tree] = name

    def code_on_main(self, files):
        """Refuses a commit on main that has code in it. `files` is what it has in it."""
        code = sorted(f for f in files if re.match(r'"?viewer/(?!docs/)', f))
        if code:
            more = f" and {len(code) - 1} more" if len(code) > 1 else ""
            self.refuse(f"{MAIN} is the released version: code reaches it only with a release, and this commits "
                        f"{code[0]}{more} straight on it",
                        "Commit on the ticket's own branch: git switch -c feature/<name> (bugfix/<name>, or "
                        "hotfix/<name> for what can't wait for the next release) takes the changes along")

    def changed(self, folder, paths, new):
        """The files under these paths that differ from the last commit, and with `new` those git doesn't know yet."""
        if not paths:
            return set()
        files = git(folder, "diff", *NAMES, "HEAD", "--", *paths).split("\n")
        if new:
            files += git(folder, "ls-files", "--others", "--exclude-standard", "--full-name", "--", *paths).split("\n")
        return set(files)

    # git's commands

    def git_add(self, args):
        """Notes what a later commit of the line will have in it. `-u` takes no new files."""
        flags, paths = split(args)
        update = {"-u", "--update"} & set(flags)
        if not paths and (update or {"-A", "--all"} & set(flags)):
            paths = [":/"]
        if not {"-n", "--dry-run"} & set(flags):
            self.added.setdefault(self.tree, []).append((self.folder, paths, not update))

    def git_commit(self, args):
        """Code straight on main. A merge in progress goes on."""
        flags, paths = split(args, "-m --message -F --file -C --reuse-message -c --reedit-message -t --template "
                                   "--author --date --cleanup --trailer --fixup --squash --pathspec-from-file")
        if self.branch() != MAIN or "--dry-run" in flags or os.path.exists(os.path.join(self.place, "MERGE_HEAD")):
            return
        staged = set(git(self.tree, "diff", "--cached", *NAMES).split("\n"))
        for added in self.added.get(self.tree, []):  # what the line adds itself isn't staged yet
            staged |= self.changed(*added)
        if paths and not {"-i", "--include"} & set(flags):  # `git commit FILE` takes that one only
            staged &= self.changed(self.folder, paths, True)
        every = [":/"] if {"-a", "--all"} & set(flags) else paths
        self.code_on_main(staged | self.changed(self.folder, every, False))

    def git_cherry_pick(self, args):
        """It and `git revert` are commits too."""
        flags, revs = split(args, "-m --mainline -s --strategy -X --strategy-option")
        if revs and self.branch() == MAIN:
            self.code_on_main(git(self.tree, "log", "--no-walk", "--format=", *NAMES, *revs, "--").split("\n"))

    git_revert = git_cherry_pick

    def git_push(self, args):
        """Takes a push apart into its branches and tags."""
        flags, specs = split(args, "-o --push-option --receive-pack --exec --repo")
        remote = flags["--repo"] if "--repo" in flags else specs.pop(0) if specs else ""
        if {"-n", "--dry-run", "-d", "--delete"} & set(flags) or re.match(r"[.~/\\]|[a-zA-Z]:[\\/]", remote):
            return  # nothing goes out, or it goes to a folder on this PC
        every, tags = {"--all", "--branches", "--mirror"} & set(flags), {"--tags", "--follow-tags"} & set(flags)
        if every:
            self.refuse(f"The preview and the tmp/ branches stay on this PC, and {min(every)} pushes them too",
                        "Name the branch to push")
        if tags:
            self.refuse(f"A v* tag publishes its release, and {min(tags)} pushes every one there is",
                        "Push the one tag by its name, once the product owner has said yes to it")
        if not specs and not every and "--tags" not in tags:
            specs = ["HEAD"]
        while specs:
            spec = specs.pop(0)
            if spec == "tag" and specs:
                spec = f"refs/tags/{specs.pop(0)}"
            force = bool({"-f", "--force", "--force-with-lease"} & set(flags)) or spec.startswith("+")
            source, _, target = spec.lstrip("+").partition(":")
            if "*" in source:
                found = fnmatch.filter(git(self.tree, "for-each-ref", "--format=%(refname)").split(), source)
                private = [name for name in found if re.match(rf"refs/heads/({PREVIEW}$|tmp/)", name)]
                specs += [f"+{name}" if force else name for name in private[:1] or found]  # one says enough
            elif source:  # without one it deletes
                self.pushes(self.named(source), self.named(target or source), force)

    def pushes(self, source, target, force):
        """Looks at one branch or tag of a push."""
        tag = re.fullmatch(r"(?:refs/tags/)?(v\d.*)", target)
        if tag and not self.is_ref(f"refs/heads/{target}"):
            return self.publishes(tag[1])
        if PREVIEW in (source, target) or "tmp/" in (source[:4], target[:4]):
            self.refuse(f"The preview and the tmp/ branches stay on this PC, and this pushes {source}",
                        "Push the features' own branches")
        elif self.has_preview(source):
            self.refuse(f"{source} has the preview in it, and with it every unfinished feature: such a branch is never "
                        "pushed", f"Bring its own commits to a branch from {MAIN} (git cherry-pick), and push that")
        if force and re.fullmatch(rf"{MAIN}|release/.*", target):
            back = ("take code back out of it, revert it on a hotfix/<name> branch and merge that" if target == MAIN
                    else "take something back, revert it on top (git revert)")
            self.refuse(f"A forced push to {target} can drop commits that others build on",
                        f"Merge what is there (git pull) and push without force. To {back}")

    def publishes(self, version):
        """Refuses to push a version's tag unless the product owner's yes is noted for it. (A file written by
        PowerShell may be UTF-16.)"""
        notes = Path(places(self.tree)[2]).parent / NOTES
        data = notes.read_bytes() if notes.is_file() else b""
        text = data.decode("utf-16" if data[:2] in (b"\xff\xfe", b"\xfe\xff") else "utf-8-sig", "replace")
        if not re.search(rf"^\W*{re.escape(version)}\W+yes\b", text, re.M | re.I):
            self.refuse(f"Pushing the tag {version} publishes the release, and the product owner's yes to it isn't "
                        "noted", f"Ask them. After their yes the lead adds a line to {notes.as_posix()}: "
                        f'"{version}: yes, <date>, <their words>"')

    def git_merge(self, args):
        """The preview into another branch."""
        for rev in split(args, "-m -F --file -s --strategy -X --strategy-option --into-name --cleanup")[1]:
            self.brings(rev)

    def git_pull(self, args):
        """`git pull . BRANCH` merges a branch of this PC. The preview is nowhere else."""
        remote, *revs = split(args, "-s --strategy -X --strategy-option")[1] or [""]
        for rev in revs if remote == "." else []:
            self.brings(rev)

    def git_rebase(self, args):
        """Onto the preview. (`--onto main chore/unreleased-preview` takes a branch off it, and passes.)"""
        flags, rest = split(args, "--onto -s --strategy -X --strategy-option -x --exec")
        if len(rest) > 1:
            self.on[self.tree] = self.named(rest[1])
        for rev in [flags["--onto"]] if "--onto" in flags else rest[:1]:
            self.brings(rev)

    def git_reset(self, args):
        """To the preview's commit."""
        rest = split(args)[1]
        if len(rest) == 1:
            self.brings(rest[0])

    def git_switch(self, args):
        """To a branch, or a new one."""
        flags, rest = split(args, "-c --create -C --force-create -b -B --orphan")
        new = [flags[f] for f in ("-c", "--create", "-C", "--force-create", "-b", "-B") if f in flags]
        rev = self.named(rest[0]) if rest else ""
        if new:
            self.begins(new[0], rev or "HEAD")
        elif {"-d", "--detach", "--orphan"} & set(flags):
            self.on[self.tree] = ""
        elif rev in self.starts or any(self.is_ref(f"refs/{kind}/{rev}") for kind in ("heads", "remotes/origin")):
            self.on[self.tree] = rev
        elif not os.path.exists(os.path.join(self.folder, rev)):  # `git checkout FILE` stays on its branch
            self.on[self.tree] = ""

    def git_checkout(self, args):
        """As `git switch`, but `git checkout main -- FILE` changes files only."""
        if "--" not in args:
            self.git_switch(args)

    def git_branch(self, args):
        """Deletes, renames, copies or starts one."""
        flags, rest = split(args, "-u --set-upstream-to --contains --no-contains --merged --no-merged --points-at "
                                  "--sort --format")
        old = rest[0] if len(rest) > 1 else "HEAD"
        if "-D" in flags or ({"-d", "--delete"} & set(flags) and {"-f", "--force"} & set(flags)):
            self.refuse("git branch -D deletes a branch even where its commits are nowhere else",
                        "Use git branch -d, from a worktree whose branch has those commits (git -C <folder> branch -d "
                        "<name>). Where they are nowhere else, ask the user to do it")
        elif rest and not NO_NEW & set(flags):
            if {"-m", "-M", "--move"} & set(flags):
                self.begins(rest[-1], old, move=self.named(old) == self.branch())
            elif {"-c", "-C", "--copy"} & set(flags):
                self.begins(rest[-1], old, move=False)
            else:
                self.begins(rest[0], rest[1] if len(rest) > 1 else "HEAD", move=False)

    def git_worktree(self, args):
        """`git worktree add` starts a branch too: the one it is given, or one named after the folder."""
        flags, rest = split(args[1:], "-b -B --reason")
        if args[:1] == ["add"] and rest:
            name = flags.get("-b") or flags.get("-B")
            if not name and len(rest) == 1 and not {"-d", "--detach"} & set(flags):
                folder = os.path.basename(rest[0].replace("\\", "/").rstrip("/"))
                name = None if self.is_ref(f"refs/heads/{folder}") else folder
            if name:
                self.begins(name, rest[1] if len(rest) > 1 else "HEAD", move=False)

    def git_stash(self, args):
        """A stash without a name, or the top one taken, applied or dropped, whosever it is."""
        flags, rest = split(args, "-m --message")
        does = rest.pop(0) if args and not args[0].startswith("-") else "push"
        named = {"-m", "--message"} & set(flags) if does == "push" else rest
        if does == "clear" or (does in ("push", "save", "pop", "apply", "drop") and not named):
            self.refuse("The stash is shared by all the worktrees, and a bare git stash, pop, apply or drop can take "
                        "another agent's changes", "Commit the work in progress on your branch. Or give it a name (git "
                        'stash push -u -m "<ticket and role>"), find it (git stash list --format="%H %gs") and take it '
                        "back by its hash (git stash apply <hash>)")

    # The build slots

    def slot(self, command):
        """Refuses a build in a slot that another worktree has: cargo's own, or one through tools/heavy.py."""
        words = command.words
        launcher = next((i for i, w in enumerate(words[:3]) if program(w) == "heavy.py"), None)
        if program(words[0]) != "cargo" and launcher is None:
            return
        sys.path.append(str(LAUNCHER.parent))
        try:
            from heavy import kind_of, slot_owner
        except ImportError:
            return  # an older main checkout
        own = words[:words.index("--")] if "--" in words else words
        if launcher is not None:
            flags = split(own[launcher:], "--slot --threads --kind --timeout")[0]
            number = re.fullmatch(r"\d", str(flags.get("--slot")))
        else:
            target = split(own, "--target-dir")[0].get("--target-dir") or command.names.get("CARGO_TARGET_DIR")
            number = kind_of(words) and re.search(r"(?<=[\\/]bf_slot)\d(?=[\\/]?$)", str(target))
        tree = places(command.folder)[0] if number and command.folder and os.path.isdir(command.folder) else ""
        owner = tree and slot_owner(number[0])
        if owner and not owner.samefile(tree):
            self.refuse(f"Build slot {number[0]} is taken by another worktree, {owner}",
                        "Build in the slot the lead gave you. If it is this one, take it first: python "
                        f'"{LAUNCHER.as_posix()}" take {number[0]}', "Building and running")


def reasons(line, powershell, folder):
    """Why a line is blocked: a text for each rule it is against."""
    guard = Guard()
    if re.search("git|cargo|heavy", line, re.I):
        for command in commands(line, powershell, folder):
            guard.take(command)
    return list(dict.fromkeys(guard.reasons))


def main():
    """Reads the payload, prints the reasons and returns the exit code."""
    payload = json.load(sys.stdin.buffer)
    line = (payload.get("tool_input") or {}).get("command") or ""
    found = reasons(line, payload.get("tool_name") == "PowerShell", payload.get("cwd"))
    print(*found, sep="\n", file=sys.stderr)
    return 2 if found else 0


if __name__ == "__main__":
    sys.exit(main())
