"""Copies the test programs that Cargo made into one folder.

Usage: collect-tests.py <messages of cargo test --no-run --message-format=json> <folder>
"""
import json, pathlib, shutil, sys

messages, folder = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
count = 0
for line in messages.read_text().splitlines():
    message = json.loads(line) if line.startswith("{") else {}
    program = message.get("executable")
    if message.get("reason") == "compiler-artifact" and program and message["profile"]["test"]:
        part = pathlib.Path(message["manifest_path"]).parent.name
        shutil.copy(program, folder / f"{part}-{message['target']['name']}.exe")
        count += 1
print(f"{count} test programs")
