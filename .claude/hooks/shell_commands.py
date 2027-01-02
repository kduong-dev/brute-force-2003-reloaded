"""What a shell line runs, command by command, for the hooks beside this file (remind_heavy.py, guard_branches.py).

It follows a Bash or PowerShell line as far as the hooks need it: quotes, variables set in the line, `cd`, loops
over a list, $(...), `bash -c "..."`, and programs that only start another (env, nice, timeout, tools/heavy.py). Text
that is only an argument, such as a commit message, a heredoc or a search for "cargo build", is no command.

What it can't know stays as it is written ($NAME, a *), and a folder it can't tell is None. A command inside a
script file isn't seen: the hooks guard against slips, not against intent.
"""
import os
import re
from collections import namedtuple

# One command: its program and arguments, the folder it runs in, the environment (with the line's own variables), and
# whether tools/heavy.py starts it
Command = namedtuple("Command", "words folder names heavy")
# A piece of a word: a "text", a "name" (a variable, whose key is `value`) or a "run" ($(...), whose tokens are
# `value`). `text` is what stands in the line. An unquoted variable of Bash's may hold several words
Part = namedtuple("Part", "kind text quoted value", defaults=(None,))

# Bash's words that frame commands, and stand where a command could
FRAME = {"if", "then", "else", "elif", "fi", "while", "until", "do", "done", "{", "}", "!", "esac"}
# Programs that only start another one: their options that take a word, and how many words of their own come first
STARTERS = {"command": ("", 0), "exec": ("-a", 0), "nohup": ("", 0), "winpty": ("", 0), "time": ("-f -o", 0),
            "nice": ("-n", 0), "env": ("-u -C", 0), "timeout": ("-k -s", 1), "stdbuf": ("-i -o -e", 0),
            "xargs": ("-I -n -P -L -d -a -s -E", 0)}
GO = {"cd", "chdir", "sl", "set-location", "pushd", "push-location"}
BACK = {"popd", "pop-location"}
# A line with more commands than this is a program of its own: what follows isn't looked at
MOST = 1000


def commands(line, powershell, folder):
    """The commands a line runs, in order."""
    shell = _Shell(powershell, folder, dict(os.environ), False, [])
    shell.walk(_Reader(line, powershell).tokens())
    return shell.found


def program(word):
    """A program's name without its folder and .exe."""
    return re.sub(r"\.(exe|cmd|bat)$", "", re.split(r"[\\/]", word)[-1].lower())


def path(word, folder):
    """The absolute path a word names from `folder`, as Windows writes it, or None if it can't be told."""
    word = re.sub(r"^~(?=$|[\\/])", lambda _: os.path.expanduser("~"), word)
    word = re.sub(r"^/([a-zA-Z])(?=$|/)", r"\1:/", word)  # Git Bash's /c/Users
    if re.search(r"[$*?`]", word) or word.startswith("/") or not (folder or os.path.isabs(word)):
        return None
    return os.path.normpath(os.path.join(folder or "", word)).replace("\\", "/")


class _Reader:
    """Cuts a line into tokens: a word is a list of parts, an operator (; && | newline ...) a string."""

    def __init__(self, text, powershell):
        self.text, self.powershell, self.at = text.replace("\r\n", "\n"), powershell, 0
        self.escape = "`" if powershell else "\\"

    def tokens(self, inner=False):
        """The tokens to the end of the line, or of the $(...) whose inside this is. Redirections are left out."""
        text, ps, found, word, depth = self.text, self.powershell, [], None, 0
        ends, skip = [], None  # the last lines of the heredocs to come; what the next word is, if no argument

        def finish():
            nonlocal word, skip
            if word is not None:
                if skip == "heredoc":
                    ends.append("".join(p.text for p in word))
                elif not skip:
                    found.append(word)
                word = skip = None

        while self.at < len(text):
            at, c = self.at, text[self.at]
            part = None
            if c == self.escape:
                self.at += 2
                if text[at + 1:at + 2] != "\n":
                    part = Part("text", text[at + 1:at + 2], True)
            elif c == "#" and word is None:
                self.past("\n", at, keep=True)
            elif ps and text.startswith("<#", at):
                self.past("#>", at)
            elif ps and text[at:at + 3] in ("@'\n", '@"\n'):
                self.past("\n" + text[at + 1] + "@", at + 2)
                part = Part("text", text[at + 3:self.at - 3], True)
            elif c == "'" or (text.startswith("$'", at) and not ps):
                part = self.single()
            elif c == '"':
                word = (word or []) + self.double()
            elif c == "$":
                part = self.dollar(False)
            elif c == "`":
                part = self.backticks(False)
            elif c == "\n":
                finish()
                found.append(c)
                self.at += 1
                for end in ends:
                    # the heredoc's own lines. <<- lets its last one be indented
                    last = re.compile(rf"^\t*{re.escape(end)}$", re.M).search(text, self.at)
                    self.at = last.end() if last else len(text)
                ends = []
            elif c.isspace():
                finish()
                self.at += 1
            elif c in "<>" or text.startswith("&>", at):
                if word and len(word) == 1 and re.fullmatch(r"[\d*]", word[0].text):
                    word = None  # the 2 of 2>
                finish()
                if text[at:at + 2] in ("<(", ">(") and not ps:
                    self.at += 2
                    part = Part("run", "<(...)", False, self.tokens(True))
                else:
                    sign = re.compile(r"&>>?|<<<|<<-?|<>|>>|>\||[<>]&?").match(text, at)[0]
                    self.at += len(sign)
                    skip = "heredoc" if sign in ("<<", "<<-") else "file"
            elif c in ";&|()" or (ps and c in "{}"):
                finish()
                skip = None
                if c == ")" and inner and not depth:
                    self.at += 1
                    return found
                depth += (c == "(") - (c == ")")
                sign = text[at:at + 2] if text[at:at + 2] in ("&&", "||", ";;", "|&") else c
                found.append(sign)
                self.at += len(sign)
            else:
                end = re.compile(r"[\s'\"$`\\;&|()<>{}]").search(text, at + 1)
                self.at = end.start() if end else len(text)
                part = Part("text", text[at:self.at], False)
            if part:
                word = (word or []) + [part]
        finish()
        return found

    def past(self, end, start, keep=False):
        """Goes past the next `end`, or to it with `keep`."""
        at = self.text.find(end, start)
        self.at = len(self.text) if at < 0 else at if keep else at + len(end)

    def single(self):
        """A string in single quotes, or Bash's $'...'."""
        start = self.at + 1 + (self.text[self.at] == "$")
        if start > self.at + 1:
            ends = re.compile(r"(?:[^'\\]|\\.)*", re.S).match(self.text, start).end()
            self.at = ends + 1
            return Part("text", re.sub(r"\\(.)", r"\1", self.text[start:ends], flags=re.S), True)
        ends = re.compile(r"(?:[^']|'')*" if self.powershell else r"[^']*").match(self.text, start).end()
        self.at = ends + 1
        return Part("text", self.text[start:ends].replace("''", "'"), True)

    def double(self):
        """The parts of a string in double quotes."""
        parts = [Part("text", "", True)]
        self.at += 1
        while self.at < len(self.text):
            c, following = self.text[self.at], self.text[self.at + 1:self.at + 2]
            if c == '"' and not (self.powershell and following == '"'):
                self.at += 1
                break
            if c == "$":
                parts.append(self.dollar(True))
            elif c == "`" and not self.powershell:
                parts.append(self.backticks(True))
            elif c == '"' or (c == self.escape and (self.powershell or following in '$`"\\\n')):
                self.at += 2
                parts.append(Part("text", following.strip("\n"), True))
            else:
                end = re.compile(r"[\"$`\\]").search(self.text, self.at + 1)
                start, self.at = self.at, end.start() if end else len(self.text)
                parts.append(Part("text", self.text[start:self.at], True))
        return parts

    def backticks(self, quoted):
        """Bash's `...`, which is a $(...)."""
        at = self.at
        self.past("`", at + 1)
        inside = _Reader(self.text[at + 1:self.at - 1], False).tokens()
        return Part("run", self.text[at:self.at], quoted, inside)

    def dollar(self, quoted):
        """A variable or a $(...)."""
        text, at = self.text, self.at
        if text.startswith("$(", at):
            self.at += 2
            inside = self.tokens(True)
            return Part("run", text[at:self.at], quoted, inside)
        name = re.compile(r"\$(?:(env:)?(\w+)|\{(env:)?([\w()]+)\})", re.I).match(text, at)
        if not name:
            self.at += 1
            return Part("text", "$", quoted)
        self.at, key = name.end(), name[2] or name[4]
        # PowerShell's own variables are none of the environment's, and its names take any case
        key = key if not self.powershell else key.upper() if name[1] or name[3] else "$" + key.lower()
        return Part("name", name[0], quoted, key)


class _Shell:
    """Follows a line's commands as one shell: the folder it is in, and what its variables hold."""

    def __init__(self, powershell, folder, names, heavy, found):
        self.powershell, self.folder, self.names, self.heavy, self.found = powershell, folder, names, heavy, found
        self.before = []  # the folders `popd` and `cd -` go back to

    def inner(self, **changes):
        """A shell started from this one: what it changes ends with it."""
        now = {"powershell": self.powershell, "folder": self.folder, "names": self.names, "heavy": self.heavy} | changes
        return _Shell(**now | {"names": dict(now["names"])}, found=self.found)

    def walk(self, tokens):
        """Takes the commands of a line one after the other."""
        shell, outer, at = self, [], 0
        while at < len(tokens) and len(self.found) < MOST:
            end = next((i for i in range(at, len(tokens)) if isinstance(tokens[i], str)), len(tokens))
            words, operator = tokens[at:end], tokens[end] if end < len(tokens) else None
            at, first = end + 1, None
            for p in (p for word in words for p in word if p.kind == "run"):
                shell.inner().walk(p.value)
            while words and not shell.powershell:
                first = shell.plain(words[0])
                if first not in FRAME and first != "function":
                    break
                words = words[2 if first == "function" else 1:]
            if first == "for" and len(words) > 2 and shell.plain(words[2]) == "in":
                end = shell.done(tokens, at)
                for value in [v for w in words[3:] for v in shell.texts(w)][:50]:
                    shell.names[shell.plain(words[1])] = value
                    shell.walk(tokens[at:end])
                at = end
            elif words and first != "case":
                shell.take(words)
            if operator == "(" and not shell.powershell:
                outer.append(shell)
                shell = shell.inner()
            elif operator == ")" and outer:
                shell = outer.pop()

    def done(self, tokens, at):
        """Where the loop body that starts at `at` ends: after its own `done`."""
        depth, first = 0, True
        for i in range(at, len(tokens)):
            if isinstance(tokens[i], str):
                first = True
            elif first:
                word = self.plain(tokens[i])
                depth += (word == "do") - (word == "done")
                if word == "done" and depth <= 0:
                    return i + 1
                first = word in FRAME
        return len(tokens)

    @staticmethod
    def plain(word):
        """A word's text if nothing in it is quoted or unknown."""
        return word[0].text if len(word) == 1 and word[0].kind == "text" and not word[0].quoted else None

    def texts(self, word, split=True):
        """What a word stands for: one text, or several where Bash splits a variable that isn't quoted."""
        found = [None]
        for p in word:
            value = self.names.get(p.value) if p.kind == "name" else None
            if p.kind != "text" and p.text.strip("${()}`").lower() == "pwd":
                value = self.folder
            if value is None:
                pieces = [p.text]
            else:
                whole = p.quoted or self.powershell or not split or "$(" in value
                pieces = [value] if whole else value.split()
            if pieces:
                found[-1] = (found[-1] or "") + pieces[0]
                found += pieces[1:]
        return [f for f in found if f is not None]

    def take(self, words):
        """Takes one simple command: NAME=value in front, then what is left."""
        if self.powershell:
            words, names = self.assigned(words), {}
        else:
            names = {}
            while words:
                name = not words[0][0].quoted and re.match(r"([A-Za-z_]\w*)\+?=", words[0][0].text)
                if words[0][0].kind != "text" or not name:
                    break
                value = [words[0][0]._replace(text=words[0][0].text[name.end():]), *words[0][1:]]
                names[name[1]] = "".join(self.texts(value, split=False))
                words = words[1:]
        if words:
            self.start([t for w in words for t in self.texts(w)], names)
        else:
            self.names.update(names)

    def assigned(self, words):
        """Takes PowerShell's `$name = ...`: a value is kept, and a command on the right is what is left to run."""
        name = words[0][0] if words[0][0].kind == "name" and not words[0][0].quoted else None
        if not name:
            return words
        rest = [list(words[0][1:]), *words[1:]] if words[0][1:] else words[1:]
        sign = re.match(r"[+]?=", rest[0][0].text) if rest and rest[0][0].kind == "text" else None
        if not sign:
            return words
        rest[0] = [rest[0][0]._replace(text=rest[0][0].text[sign.end():]), *rest[0][1:]]
        rest = [w for w in rest if "".join(p.text for p in w) or w[0].quoted]
        value = len(rest) == 1 and all(p.quoted or p.kind == "name" or p.text.isdigit() for p in rest[0] if p.text)
        text = "".join(self.texts(rest[0])) if value and sign[0] == "=" else "$null"
        self.names[name.value] = None if text == "$null" else text
        return [] if value else rest

    def start(self, words, names):
        """Follows one command's words to the program they start in the end."""
        heavy = self.heavy
        while words:
            name, rest = program(words[0]), words[1:]
            if name in STARTERS:
                takes, own = STARTERS[name]
                words = self.after_options(rest, takes.split())[own:]
                while name == "env" and words and re.match(r"\w+=", words[0]):
                    key, _, value = words[0].partition("=")
                    names, words = names | {key: value}, words[1:]
                continue
            python = re.fullmatch(r"py|python[\d.]*", name)
            script = self.after_options(rest, ("-X", "-W", "-c", "-m")) if python else words
            if script and program(script[0]) == "heavy.py" and "--" in script:
                self.found.append(Command(words, self.folder, self.names | names, heavy))
                words, heavy = script[script.index("--") + 1:], True
                continue
            line = self.line(name, rest)
            if line:
                inner = self.inner(powershell=line[0], names=self.names | names, heavy=heavy)
                shell = self if name == "eval" else inner
                return shell.walk(_Reader(line[1], line[0]).tokens())
            if name in GO or name in BACK:
                return self.go(name, [w for w in rest if w == "-" or not w.startswith("-")])
            if name in ("export", "declare", "typeset", "local", "readonly", "set"):
                self.names.update(w.split("=", 1) for w in rest if re.match(r"\w+=", w))
            elif name == "unset":
                self.names.update(dict.fromkeys(rest))
            elif name in ("start-process", "saps"):
                own = ("-WorkingDirectory", "-WindowStyle", "-Verb")
                words = " ".join(self.after_options(rest, own, values=True)).replace(",", " ").split()
                continue
            return self.found.append(Command(words, self.folder, self.names | names, heavy))

    @staticmethod
    def after_options(words, takes, values=False):
        """The words after a program's options, of which those in `takes` have a word of their own. With `values` the
        options may stand anywhere, and the others' words stay (PowerShell's -FilePath X)."""
        left = []
        while words:
            if words[0].startswith("-") and len(words[0]) > 1:
                if words[0] == "--":
                    return left + words[1:]
                words = words[2 if words[0] in takes else 1:]
            elif values:
                left, words = [*left, words[0]], words[1:]
            else:
                return words
        return left

    def line(self, name, rest):
        """The line a shell is given to run, as (whether it is PowerShell's, the line), or None."""
        if name == "eval":
            return self.powershell, " ".join(rest)
        # cmd quotes and joins commands much as PowerShell does. Git Bash writes its /c as //c
        option = {"bash": r"-\w*c", "sh": r"-\w*c", "zsh": r"-\w*c", "powershell": r"-c\w*", "pwsh": r"-c\w*",
                  "cmd": r"//?[ck]"}.get(name)
        at = next((i for i, w in enumerate(rest) if option and re.fullmatch(option, w, re.I)), None)
        if at is None or at + 1 >= len(rest):
            return None
        return (False, rest[at + 1]) if name in ("bash", "sh", "zsh") else (True, " ".join(rest[at + 1:]))

    def go(self, name, words):
        """Changes the folder."""
        if name in BACK or words[:1] == ["-"]:
            self.folder = self.before.pop() if self.before else None
        else:
            self.before.append(self.folder)
            self.folder = path(words[0] if words else "~", self.folder)
