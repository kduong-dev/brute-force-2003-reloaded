"""Keep a "Built" progress bar at the top of every open milestone's description.

GitHub's own bar counts closed tickets only, and a finished ticket stays open (label `built`) until
its release is out. This bar counts both: closed tickets, and open ones labelled `built`.

    python tools/milestone_bars.py            show what would change, and change nothing
    python tools/milestone_bars.py --write    write the bars

.github/workflows/milestone-bars.yml runs it with --write whenever a ticket's state, milestone or
`built` label changes. It needs the `gh` program, logged in (or GH_TOKEN set), and takes the
repository from GITHUB_REPOSITORY, or from the folder it runs in. Only the bar's own line is
rewritten: the rest of a description is left as it is. A milestone without tickets gets no bar.
"""

import json
import os
import re
import subprocess
import sys

# The label of a ticket that is finished and waits for its release.
BUILT = "built"
# How many blocks the bar has.
WIDTH = 10
# The bar's line as this script writes it, with the blank lines under it: what it replaces next time.
LINE = re.compile(r"\ABuilt: [█░]+ \d+ of \d+[^\r\n]*(?:\r?\n)*")


def gh(*args, body=None):
    """Run `gh api` and return its JSON. A failure stops the script with gh's own message."""
    command = ["gh", "api", *args]
    if body is not None:
        command += ["--input", "-"]
    done = subprocess.run(
        command,
        input=None if body is None else json.dumps(body),
        capture_output=True,
        encoding="utf-8",
    )
    if done.returncode:
        sys.exit(f"gh api {args[0]}: {done.stderr.strip()}")
    return json.loads(done.stdout)


def pages(path):
    """Every entry of a list that comes in pages."""
    return [entry for page in gh(path, "--paginate", "--slurp") for entry in page]


def bar_line(closed, built, total):
    """The bar's line: full only when every ticket is finished, and never empty once one is."""
    done = closed + built
    full = max(done * WIDTH // total, min(done, 1))
    waiting = ", waiting for release" if done == total and built else ""
    return f"Built: {'█' * full}{'░' * (WIDTH - full)} {done} of {total}{waiting}"


def with_bar(description, line):
    """The description with its bar replaced, or with one put at the top. No line takes the bar out."""
    rest = LINE.sub("", description)
    return "\n\n".join(part for part in (line, rest) if part)


def count(issues):
    """Closed, built (and open) and all tickets of each milestone, by its number."""
    counts = {}
    for issue in issues:
        milestone = issue.get("milestone")
        if not milestone or "pull_request" in issue:
            continue
        tally = counts.setdefault(milestone["number"], [0, 0, 0])
        if issue["state"] == "closed":
            tally[0] += 1
        elif any(label["name"] == BUILT for label in issue["labels"]):
            tally[1] += 1
        tally[2] += 1
    return counts


def main():
    """Work out every open milestone's bar and write the ones that changed."""
    sys.stdout.reconfigure(encoding="utf-8")
    args = sys.argv[1:]
    if args not in ([], ["--write"]):
        sys.exit(__doc__)
    repo = "repos/" + os.environ.get("GITHUB_REPOSITORY", "{owner}/{repo}")
    milestones = pages(f"{repo}/milestones?state=open&per_page=100")
    counts = count(pages(f"{repo}/issues?milestone=*&state=all&per_page=100"))
    changed = 0
    for milestone in milestones:
        tally = counts.get(milestone["number"])
        old = milestone["description"] or ""
        line = bar_line(*tally) if tally else ""
        new = with_bar(old, line)
        if new == old:
            continue
        changed += 1
        print(f"{milestone['title']}: {line or 'no tickets, bar taken out'}")
        if args:
            gh(f"{repo}/milestones/{milestone['number']}", "-X", "PATCH", body={"description": new})
    print(f"{changed} of {len(milestones)} bars {'written' if args else 'would change'}")


if __name__ == "__main__":
    main()
