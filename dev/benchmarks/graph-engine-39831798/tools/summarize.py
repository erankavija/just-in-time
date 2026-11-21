"""Derive the README's computed figures from the saved outputs of a measurement directory.

  summarize.py [DIR]   DIR defaults to the record directory; prints to stdout, and each
                       directory keeps its output as summary.txt
"""
import json
import re
import statistics
import sys
from pathlib import Path

sys.dont_write_bytecode = True
RECORD = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else Path(__file__).resolve().parents[1]


def counter(path, event):
    """One event's count from a `perf stat -o` file."""
    m = re.search(rf"^\s*([\d,.]+)\s+(?:msec\s+)?{re.escape(event)}", path.read_text(), re.M)
    return float(m[1].replace(",", ""))


def grid():
    cells = [line.split("\t") for line in (RECORD / "g8-grid/cells.tsv").read_text().splitlines()[1:]]
    runs = {(int(n), int(k)): [counter(RECORD / f"g8-grid/{n}-{k}.r{r}.perf-stat.txt", "instructions:u") for r in (1, 2)]
            for n, k, _, _ in cells}
    median = {cell: statistics.median(v) for cell, v in runs.items()}
    print("## issue delete grid (instructions:u, median of 2 runs)")
    print("n\tk\tdependents\tinstructions_M\tspread_%\tabove_k0_M\tper_dependent_M")
    for n, k, _, dependents in cells:
        cell, base = (int(n), int(k)), median[(int(n), 0)]
        spread = 100 * (max(runs[cell]) - min(runs[cell])) / median[cell]
        above = median[cell] - base
        per = f"{above / int(dependents) / 1e6:.2f}" if int(k) else ""
        print(f"{n}\t{k}\t{dependents}\t{median[cell] / 1e6:.1f}\t{spread:.3f}\t{above / 1e6:.1f}\t{per}")
    g8 = median[(3000, 300)] / median[(300, 30)]
    repo = median[(3000, 0)] / median[(300, 0)]
    linear = median[(3000, 0)] + 10 * (median[(300, 30)] - median[(300, 0)])
    print(f"G8 cells (300,30)->(3000,300) ratio\t{g8:.2f}")
    print(f"few-dependent repository term (300,0)->(3000,0) ratio\t{repo:.2f}")
    print(f"dependent term growth k 1000->3000\t"
          f"{(median[(3000, 3000)] - median[(3000, 0)]) / (median[(3000, 1000)] - median[(3000, 0)]):.2f}")
    print(f"per-dependent growth k 1000->3000\t"
          f"{((median[(3000, 3000)] - median[(3000, 0)]) / 3000) / ((median[(3000, 1000)] - median[(3000, 0)]) / 1000):.2f}")
    print(f"10N with the dependent term linear from (300,30)\t{linear / 1e6:.1f} M\tratio {linear / median[(300, 30)]:.2f}")


def batch_create():
    print("\n## batch-create (perf stat)")
    stats = {n: (counter(RECORD / f"batch-create/{n}.perf-stat.txt", "instructions:u"),
                 counter(RECORD / f"batch-create/{n}.perf-stat.txt", "task-clock:u")) for n in (300, 3000, 10000)}
    for n, (instructions, ms) in stats.items():
        print(f"{n}\tinstructions {instructions / 1e9:.3f} G\ttask-clock {ms / 1000:.3f} s")
    print(f"instructions ratio 300->3000\t{stats[3000][0] / stats[300][0]:.1f}")
    print(f"task-clock ratio 300->3000\t{stats[3000][1] / stats[300][1]:.1f}")


def rerun():
    print("\n## rerun against the regenerated baseline (instructions ratio)")
    first, again = (json.loads((RECORD / name).read_text()) for name in ("cost-slope-run.json", "cost-slope-rerun.json"))
    ratio = lambda doc: {e["id"]: e["metrics"]["instructions"]["ratio"] for e in doc["scenarios"] if e["gated"] == ["instructions"]}
    a, b = ratio(first), ratio(again)
    for sid in a:
        print(f"{sid}\t{a[sid]}\t{b[sid]}\t{100 * (b[sid] - a[sid]) / a[sid]:+.2f} %")
    print(f"largest deviation\t{max(abs(b[s] - a[s]) / a[s] for s in a) * 100:.2f} %")
    print(f"rerun commit {again['commit']} exit {again['exit_status']} host {again['host']}")


grid()
batch_create()
if (RECORD / "cost-slope-rerun.json").exists():
    rerun()
