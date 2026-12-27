"""Read the fixed MM6 playability checklist and independent content inventories."""
import re
from collections import Counter


def rows(text, pattern):
    for line in text.splitlines():
        if re.match(pattern, line):
            yield [field.strip() for field in line.split("|")]


def validate(entries, expected):
    keys = [key for key, *_ in entries]
    if Counter(keys) != Counter(list(expected)):
        raise ValueError(f"Unexpected, repeated or missing IDs in {keys}")
    for key, title, test in entries:
        if not title or not re.fullmatch(r"-|[a-z][a-z0-9_]*", test):
            raise ValueError(f"Invalid evidence for {key}")
    return entries


def checklist(text):
    groups = {}
    seen = set()
    for prefix, title, body in re.findall(r"^## ([A-P]) · ([^\n]+)\n(.*?)(?=^## |\Z)", text, re.M | re.S):
        if prefix in groups:
            raise ValueError(f"Duplicate group {prefix}")
        entries = list(rows(body, r"^[A-Z]\d"))
        validate(entries, [f"{prefix}{i}" for i in range(1, 9)])
        for key, _, test in entries:
            if test != "-" and test in seen:
                raise ValueError(f"Duplicate regression for {key}")
            seen.add(test)
        groups[prefix] = (title, entries)
    if set(groups) != set("ABCDEFGHIJKLMNOP"):
        raise ValueError("Expected groups A through P")
    return groups


def inventories(base):
    def read(name):
        return (base / (name + ".md")).read_text(encoding="utf-8")

    for label, source, table, count in [
        ("Journal", "quest-index", "quest-coverage", 52),
        ("Spells", "spells", "spell-coverage", 99),
    ]:
        reference = read(source).split("## All directly referenced bits")[0]
        names = {key: title for key, title, *_ in rows(reference, r"^\d")}
        entries = []
        for key, title, test, scope in rows(read(table), r"^\d"):
            if names.get(key) != title or not scope:
                raise ValueError(f"Check {label} {key} against {source}")
            entries.append((key, title, test))
        if len(names) != count:
            raise ValueError(f"Unexpected {label} inventory size")
        yield label, validate(entries, names)

    maps = {link[1:].split("]")[0]: name for _, link, name, *_ in rows(read("maps"), r"^\d")}
    links = []
    for stems, test, scope in rows(read("map-coverage"), r"^[a-z]"):
        for stem in stems.split():
            if stem not in maps or not scope:
                raise ValueError(f"Invalid map evidence for {stem}")
            links.append((stem, maps[stem], test))
    if len(maps) != 67:
        raise ValueError("Unexpected map inventory size")
    linked = {stem for stem, _, _ in links}
    links.extend((stem, name, "-") for stem, name in maps.items() if stem not in linked)
    yield "Maps", validate(links, maps)


def scorecard(base):
    groups = checklist((base / "acceptance.md").read_text(encoding="utf-8"))
    all_rows = [row for _, entries in groups.values() for row in entries]
    return {
        "Playability": all_rows,
        "Integrated checks (subset)": [row for row in all_rows if row[0].endswith("8")],
        **{f"  {key} {title}": entries for key, (title, entries) in groups.items()},
        **dict(inventories(base)),
    }


def report(sections, gaps):
    for label, entries in sections.items():
        total = len(entries)
        linked = sum(test != "-" for _, _, test in entries)
        print(f"{label:43} {linked:3}/{total:<3} {linked/total:6.1%}")
        if gaps and label not in ("Playability", "Integrated checks (subset)"):
            for key, title, test in entries:
                if test == "-":
                    print(f"    {key}  {title}")
