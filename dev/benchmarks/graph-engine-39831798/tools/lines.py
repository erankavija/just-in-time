"""Production-line counts behind the README's "Production lines" table, from
scripts/production-lines.py at the baseline, at the measured head, and summed over the epic's
non-merge code commits (each against its first parent); plus the `#[test]` attribute delta.

  lines.py     (prints to stdout; the record keeps it as lines.txt)
"""
import os
import re
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[4]
BASE, HEAD = "f172988ca", "5f47489b6"
EPIC = ["d684b816b", "518ab8bb7", "93b58d170", "96d3f7dc4", "8e1ddee01", "d940a9754", "532d2da14",
        "5b838b71e", "6978c2d61", "e190176ed", "eafd157db", "7376e1e33", "b0b07c5b7", "9575f1831"]
FILES = ["validation/graph.rs", "validation/repository.rs", "commands/dependency.rs", "commands/issue.rs",
         "domain/queries.rs", "commands/batch_create.rs", "commands/template_expand.rs", "commands/template.rs"]


def run(*cmd):
    return subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, check=True).stdout


def modules(rev):
    """Module totals by name, with the TOTAL line under "TOTAL"."""
    out = run("python3", "-B", "scripts/production-lines.py", rev)
    return {m[2]: int(m[1]) for m in re.finditer(r"^\s*(\d+)\s+(\S+)", out, re.M)}


def file_lines(rev, path):
    body = subprocess.run(["git", "show", f"{rev}:crates/jit/src/{path}"], cwd=ROOT, capture_output=True).stdout
    if not body:
        return 0
    with tempfile.NamedTemporaryFile("wb", suffix=".rs", delete=False) as tmp:
        tmp.write(body)
    try:
        return int(run("python3", "-B", "scripts/production-lines.py", "--file", tmp.name).split()[-1])
    finally:
        os.unlink(tmp.name)


def counts(rev):
    m = modules(rev)
    return {"graph/": m["graph"], **{f: file_lines(rev, f) for f in FILES}, "crate total": m["TOTAL"]}


def tests(rev):
    out = run("git", "grep", "-c", "-E", r"^\s*#\[(tokio::)?test\]", rev, "--", "crates")
    return sum(int(line.rsplit(":", 1)[1]) for line in out.splitlines())


base, head = counts(BASE), counts(HEAD)
epic, test_delta = Counter(), 0
for commit in EPIC:
    after, before = counts(commit), counts(commit + "^")
    epic.update({k: after[k] - before[k] for k in after})
    test_delta += tests(commit) - tests(commit + "^")
print(f"module\t{BASE}\t{HEAD}\tnet\tepic")
for key in base:
    print(f"{key}\t{base[key]}\t{head[key]}\t{head[key] - base[key]:+d}\t{epic[key]:+d}")
print(f"#[test] attributes over the epic's commits\t{test_delta:+d}")
