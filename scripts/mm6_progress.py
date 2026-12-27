"""Summarize the MM6 evidence ledger, optionally checking an installed-data Cargo log."""
import argparse
from collections import Counter
from pathlib import Path
import re
import mm6_scorecard

DOCS = Path(__file__).resolve().parents[1] / "docs"
STATES = ("Verified", "Tested", "Staged", "Difference", "Missing", "Open")


def read_cases(docs=DOCS):
    tracker = (docs / "status.md").read_text(encoding="utf-8").split("## VI tracker\n", 1)[1]
    areas = {key: state for key, state in re.findall(r"^([A-Z]+) \| (\w+) \|", tracker, re.M)
             if key not in {"ID", "VII", "VIII"}}
    cases = {}
    base = docs / "mm6"
    for line in (base / "progress.md").read_text(encoding="utf-8").splitlines():
        if not line or "|" not in line or line.startswith(("Case |", "---")):
            continue
        key, state, task, evidence, test = map(str.strip, line.split("|"))
        if not re.fullmatch(r"[A-Z]+-\d+", key) or key in cases or key.split("-")[0] not in areas:
            raise ValueError(f"Unknown or duplicate case {key}")
        if state not in STATES or not task or (state in STATES[:3] and test == "-"):
            raise ValueError(f"Invalid state, task or test for {key}")
        link = re.fullmatch(r"\[.+?\]\(([^)#]+)(?:#([^)]+))?\)", evidence)
        if not link or not (base / link[1]).is_file():
            raise ValueError(f"Missing evidence for {key}")
        if link[2]:
            headings = re.findall(r"^#+ (.+)$", (base / link[1]).read_text(encoding="utf-8"), re.M)
            if link[2] not in [h.lower().replace(" ", "-") for h in headings]:
                raise ValueError(f"Missing heading for {key}")
        cases[key] = (state, task, test)
    missing = areas.keys() - {key.split("-")[0] for key in cases}
    if not cases or missing:
        raise ValueError(f"Missing cases for {sorted(missing)}")
    return areas, cases


def check_log(log, tests):
    # Cargo runs one libtest suite per crate. Only count tests from completed suites.
    passed = Counter()
    pending = []
    running = False
    completed = False
    for line in log.splitlines():
        if re.match(r"error[\[:]|test result: FAILED|test .* FAILED", line):
            raise ValueError("Provide a successful Cargo test log")
        if re.fullmatch(r"running \d+ tests?", line):
            if running or pending:
                raise ValueError("Missing test summary before next Cargo suite")
            running = True
        elif match := re.fullmatch(r"test (\S+) \.\.\. ok", line):
            pending.append(match[1].split("::")[-1])
        elif re.match(r"test result: ok\. \d+ passed\b", line):
            passed.update(pending)
            pending.clear()
            running = False
            completed = True
    if running or pending or not completed:
        raise ValueError("Provide a complete Cargo test log ending in a successful test summary")
    bad = sorted(name for name in tests if passed[name] != 1)
    if bad:
        raise ValueError(f"Missing or ambiguous passing tests: {', '.join(bad)}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--log", type=Path)
    parser.add_argument("--gaps", action="store_true", help="List every unlinked checkpoint and content entry")
    args = parser.parse_args()
    try:
        areas, cases = read_cases()
        tests = {test for _, _, test in cases.values() if test != "-"}
        sections = mm6_scorecard.scorecard(DOCS / "mm6")
        tests.update(test for rows in sections.values() for _, _, test in rows if test != "-")
        if args.log:
            check_log(args.log.read_text(encoding="utf-8"), tests)
    except (OSError, ValueError) as exc:
        parser.error(str(exc))
    print("MM6 evidence coverage — counts are unweighted, not game completion")
    for title, items in (("Tracker rows", areas.values()), ("Acceptance cases", [c[0] for c in cases.values()])):
        counts = Counter(items)
        print(f"{title} ({len(items)})  " + " · ".join(f"{key} {n}" for key, n in counts.items()))
        print(f"  Verified scope: {counts['Verified']}/{len(items)} ({counts['Verified']/len(items):.1%})")
    result = "reported passing in supplied log" if args.log else "linked, run not checked"
    print(f"{len(tests)} distinct regressions {result}")
    mm6_scorecard.report(sections, args.gaps)
    for state in ("Missing", "Difference", "Staged", "Open"):
        for key, (status, task, _) in cases.items():
            if status == state:
                print(f"{state:10} {key:10} {task}")


if __name__ == "__main__":
    main()
