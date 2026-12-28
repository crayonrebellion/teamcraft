#!/usr/bin/env python3
"""Writes packaging/licenses.html with the licenses of the fonts and the libraries in the programs.

This file is the same in Glimmerdeep, Loose Threads, and Speeders. Change it in all three games.

Usage: python3 packaging/licenses.py [--check]
With --check, the script does not write. It fails if the file does not agree with Cargo.lock.
"""
import html, json, pathlib, re, subprocess, sys

here = pathlib.Path(__file__).resolve().parent
facts = (here / "game.sh").read_text()
name_of_game, program = (re.search(rf'^{key}="(.*)"$', facts, re.M)[1] for key in ("name", "program"))
targets = ["aarch64-apple-darwin", "x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu", "x86_64-pc-windows-gnu", "aarch64-pc-windows-gnullvm"]
allowed = {"MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "Unicode-3.0", "CC0-1.0", "0BSD", "BSL-1.0", "Unlicense", "OFL-1.1", "Apache-2.0 WITH LLVM-exception", "MIT-0", "Ubuntu-font-1.0"}

packages = {}
for target in targets:
    text = subprocess.run(["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target], cwd=here.parent, capture_output=True, text=True, check=True).stdout
    data = json.loads(text)
    known = {p["id"]: p for p in data["packages"]}
    nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
    # Only the packages in the program are important. Tools for the build and the tests are not in it.
    todo, seen = [i for i, p in known.items() if p["name"] == program], set()
    while todo:
        i = todo.pop()
        if i in seen:
            continue
        seen.add(i)
        if any("proc-macro" in t["kind"] for t in known[i]["targets"]):
            continue
        if known[i]["source"]:
            packages[i] = known[i]
        todo += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]

groups, problems = {}, []
def add(name, text):
    groups.setdefault(re.sub(r"\s+", " ", text).strip(), [text.strip(), []])[1].append(name)

fonts = here.parent / "crates/app/fonts"
for file in sorted(fonts.glob("*LICENSE*")):
    add("Font: " + ("Rokkitt" if "okkitt" in file.name else "Nunito Sans"), file.read_text())
for p in sorted(packages.values(), key=lambda p: (p["name"], p["version"])):
    name = f'{p["name"]} {p["version"]}'
    choices = [c.strip(" ()") for c in re.split(r"\s+OR\s+|/", p["license"] or "")]
    if not any(all(part.strip(" ()") in allowed for part in re.split(r"\s+AND\s+", c)) for c in choices):
        problems.append(f'{name}: {p["license"]}')
    folder = pathlib.Path(p["manifest_path"]).parent
    files = sorted(f for f in folder.iterdir() if f.is_file() and re.match(r"(?i)(licen[sc]e|copying|notice|unlicense)", f.name))
    # One license is sufficient when the package gives a choice. The MIT text is the shortest.
    if " OR " in (p["license"] or "") or "/" in (p["license"] or ""):
        files = [f for f in files if "mit" in f.name.lower()] or files
    if not files:
        add(name, f'{p["license"]}\n{p["repository"] or ""}')
    for file in files:
        add(name, file.read_text(errors="replace"))
if problems:
    sys.exit("These licenses need a decision:\n" + "\n".join(problems))

parts = ["<!DOCTYPE html>\n<html lang=\"en\"><meta charset=\"utf-8\"><title>Licenses</title>\n"
         "<style>body { font: 11px -apple-system, 'Segoe UI', sans-serif; margin: 1em } pre { white-space: pre-wrap; font-size: 9px }</style>\n"
         f"<p>{name_of_game} contains these open source parts.</p>\n"]
for text, names in sorted(groups.values(), key=lambda g: (not g[1][0].startswith("Font"), g[1][0])):
    parts.append(f"<p><b>{html.escape(', '.join(dict.fromkeys(names)))}</b></p>\n<pre>{html.escape(text)}</pre>\n")
page, output = "".join(parts), here / "licenses.html"
if "--check" in sys.argv:
    if output.read_text() != page:
        sys.exit("packaging/licenses.html is old. Run: python3 packaging/licenses.py")
else:
    output.write_text(page)
print(f"{len(packages)} packages, {len(groups)} license texts, {len(page) // 1024} KB")
