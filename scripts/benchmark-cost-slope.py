#!/usr/bin/env python3
"""Measurement, fixture and verdict helper of scripts/benchmark-cost-slope.sh.

Builds every declared fixture shape at N and 10N, measures each scenario with per-child counters,
and writes one verdict document. Shapes, scenarios and the enforced set are data in
dev/benchmarks/cost-slope/baseline.json; this file owns the shape generators, sizes and thresholds,
whose reasons dev/benchmarks/cost-slope/README.md records. Exit 0 pass, 1 verdict failure, 75 when
the host cannot measure.
"""
import argparse
import ctypes
import hashlib
import json
import math
import os
import re
import shutil
import signal
import statistics
import struct
import subprocess
import sys
import threading
import time
import uuid
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

EX_FAIL, EX_TEMPFAIL = 1, 75
METRICS = ("rchar", "instructions", "syscr", "wall_ms", "cpu_ms")
TIME_METRICS = ("wall_ms", "cpu_ms")
PERF_EVENT_OPEN = {"x86_64": 298, "aarch64": 241}
# Time cap of each fixture-build step and prep command.
STEP_CAP_SECONDS = 30
ENOSPC = re.compile(r"No space left on device|os error 28|Disk quota exceeded")
# N per grown axis; a shape's `n` overrides it.
SIZES = {"issues": 300, "events": 20_000, "gate-runs": 2_000, "claims": 20_000}
# History axes gate on bytes read, the issues axis on retired instructions; the rest is advisory.
CLASSES = {
    "history": {
        "repeats": 5, "cap_seconds": 10, "gated": ["rchar"],
        "thresholds": {"rchar": 1.1, "instructions": 1.1, "syscr": 1.1, "wall_ms": 1.5, "cpu_ms": 1.5},
    },
    "graph": {"repeats": 3, "cap_seconds": 10, "gated": ["instructions"], "thresholds": dict.fromkeys(METRICS, 10.0)},
}


class EnvFault(Exception):
    """The host cannot measure: exit 75, never a verdict."""


class Failure(Exception):
    """Repository content fails before a verdict (invalid fixture, broken self-check): exit 1."""


class Capped(Exception):
    """A fixture-build step or prep command outran its time cap: its scenarios are over threshold."""


# Verdict logic: the one owning check is self_check() below.


def ratio(at_n, at_ten_n):
    return None if not at_n or at_ten_n is None else at_ten_n / at_n


def aggregate(runs):
    """One size's values: the median of its runs, or the first capped run's values, which are lower
    bounds that no median may hide."""
    capped = next((r for r in runs if r["capped"]), None)
    plain = [r for r in runs if not r["capped"]]
    values = {m: capped[m] if capped else statistics.median(r[m] for r in runs) for m in METRICS}
    spread = {
        m: round((max(r[m] for r in plain) - min(r[m] for r in plain)) / v, 4) if (v := statistics.median(r[m] for r in plain)) else 0.0
        for m in METRICS
    } if plain else {}
    return {"values": {m: round(v, 3) for m, v in values.items()}, "spread": spread, "capped": capped is not None}


def unmeasured(capped):
    """A size never run: its fixture capped, or N capped (capped) or failed (not) so 10N was skipped."""
    return {"values": {}, "spread": {}, "capped": capped}


def judge(thresholds, gated, at_n, at_ten_n, error):
    """Per-metric ratios and the scenario verdict: pass iff it ran as expected, uncapped, with every
    gated ratio at or below its threshold. A capped size makes every ratio cap-bound and over: a
    lower bound when only 10N capped, none when N capped."""
    capped = {"n": at_n["capped"], "ten_n": at_ten_n["capped"]}
    bound = capped["n"] or capped["ten_n"]
    metrics = {
        m: {
            "n": at_n["values"].get(m),
            "ten_n": at_ten_n["values"].get(m),
            "ratio": None if (r := None if capped["n"] else ratio(at_n["values"].get(m), at_ten_n["values"].get(m))) is None else round(r, 4),
            "cap_bound": bound,
            "threshold": thresholds[m],
            "gated": m in gated,
            "over": bound or r is None or r > thresholds[m],
        }
        for m in METRICS
    }
    over = sorted(m for m in gated if metrics[m]["over"])
    return {"metrics": metrics, "over": over, "capped": capped, "verdict": "fail" if over or error else "pass"}


def exit_status(entries, enforced):
    """1 when an enforced scenario fails or is missing; non-enforced scenarios never count."""
    verdicts = {e["id"]: e["verdict"] for e in entries}
    return EX_FAIL if any(verdicts.get(i) != "pass" for i in enforced) else 0


def sample(capped=False, **values):
    return {**dict.fromkeys(METRICS, 100), **values, "capped": capped}


FLAT = [sample()] * 3
SELF_CHECK_ROWS = [
    # id, gated, runs (or an unmeasured size) at N and at 10N, error, expected gated metrics over, verdict
    ("flat", ["rchar"], FLAT, FLAT, None, [], "pass"),
    ("at-threshold", ["rchar"], FLAT, [sample(rchar=110)] * 3, None, [], "pass"),
    ("over", ["rchar"], FLAT, [sample(rchar=111)] * 3, None, ["rchar"], "fail"),
    ("median-hides-outlier", ["rchar"], FLAT, [sample(), sample(), sample(rchar=900)], None, [], "pass"),
    ("advisory-over", ["rchar"], FLAT, [sample(wall_ms=900)] * 3, None, [], "pass"),
    ("time-gated-over", ["rchar", "wall_ms"], FLAT, [sample(wall_ms=900)] * 3, None, ["wall_ms"], "fail"),
    ("capped-sample-keeps-bound", ["rchar"], FLAT, [sample(), sample(), sample(True, rchar=10_000)], None, ["rchar"], "fail"),
    ("capped-flat-ten-n", ["rchar"], FLAT, [sample(True)], None, ["rchar"], "fail"),
    ("capped-n", ["rchar"], [sample(True)], unmeasured(True), None, ["rchar"], "fail"),
    ("capped-fixture", ["rchar"], FLAT, unmeasured(True), None, ["rchar"], "fail"),
    ("failed-n", ["rchar"], FLAT, unmeasured(False), "exit 2", ["rchar"], "fail"),
    ("unexpected-exit", ["rchar"], FLAT, FLAT, "exit 101", [], "fail"),
    ("zero-base", ["rchar"], [sample(rchar=0)] * 3, FLAT, None, ["rchar"], "fail"),
]
SELF_CHECK_EXITS = [
    # enforced set, expected exit status
    (set(), 0),
    ({"flat", "at-threshold", "advisory-over", "median-hides-outlier"}, 0),
    ({"flat", "over"}, EX_FAIL),
    ({"capped-sample-keeps-bound"}, EX_FAIL),
    ({"absent"}, EX_FAIL),
]


def self_check():
    def at(size):
        return aggregate(size) if isinstance(size, list) else size

    entries = [
        {"id": i, **judge(SELF_CHECK_THRESHOLDS, g, at(rn), at(rt), e), "expected": (o, v)}
        for i, g, rn, rt, e, o, v in SELF_CHECK_ROWS
    ]
    wrong = [
        f"{e['id']}: over {e['over']}, {e['verdict']} != {e['expected']}"
        for e in entries
        if (e["over"], e["verdict"]) != e["expected"]
        or (any(e["capped"].values()) and not all(m["over"] and m["cap_bound"] for m in e["metrics"].values()))
    ]
    wrong += [
        f"enforced {sorted(s)}: exit {got} != {want}"
        for s, want in SELF_CHECK_EXITS
        if (got := exit_status(entries, s)) != want
    ]
    if wrong:
        raise Failure("verdict self-check disagrees with its table: " + "; ".join(wrong))


SELF_CHECK_THRESHOLDS = dict.fromkeys(METRICS, 1.1)


# Counters.


def proc_io():
    try:
        with open("/proc/self/io") as f:
            return {k: int(v) for k, v in (line.split(": ") for line in f)}
    except (OSError, ValueError) as err:
        raise EnvFault(f"/proc/self/io unusable: {err}") from err


LIBC = ctypes.CDLL(None, use_errno=True)


def instruction_counter():
    """A perf_event_open counter of retired user instructions (instructions:u) that counts only
    children exec'd after it opens: disabled, inherit, exclude_kernel, exclude_hv, enable_on_exec."""
    nr = PERF_EVENT_OPEN.get(os.uname().machine)
    if nr is None:
        raise EnvFault(f"no perf_event_open syscall number for {os.uname().machine}")
    flags = 1 | 1 << 1 | 1 << 5 | 1 << 6 | 1 << 12
    attr = ctypes.create_string_buffer(struct.pack("IIQQQQQIIQ", 0, 64, 1, 0, 0, 0, flags, 0, 0, 0), 64)
    fd = LIBC.syscall(nr, attr, ctypes.c_long(0), ctypes.c_long(-1), ctypes.c_long(-1), ctypes.c_ulong(0))
    if fd < 0:
        errno = ctypes.get_errno()
        raise EnvFault(f"perf_event_open(instructions:u) refused: {os.strerror(errno)}")
    return fd


def run_once(cmd, cwd, env, cap, stderr_path):
    """One reaped child: wall, CPU, rchar and syscr deltas, instructions; killed at the cap."""
    fd = instruction_counter()
    fired = threading.Event()

    def kill(pid):
        fired.set()
        try:
            os.killpg(pid, signal.SIGKILL)
        except ProcessLookupError:
            pass

    try:
        before, t0 = proc_io(), time.perf_counter()
        with open(stderr_path, "wb") as err:
            child = subprocess.Popen(
                cmd, cwd=cwd, env=env, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=err,
                start_new_session=True,
            )
        timer = threading.Timer(cap, kill, (child.pid,))
        timer.start()
        _, status, usage = os.wait4(child.pid, 0)
        timer.cancel()
        wall, after = (time.perf_counter() - t0) * 1000, proc_io()
        child.returncode = os.waitstatus_to_exitcode(status)
        return {
            "wall_ms": wall,
            "cpu_ms": (usage.ru_utime + usage.ru_stime) * 1000,
            "rchar": after["rchar"] - before["rchar"],
            "syscr": after["syscr"] - before["syscr"],
            "instructions": struct.unpack("Q", os.read(fd, 8))[0],
            "exit": child.returncode,
            "capped": fired.is_set(),
        }
    finally:
        os.close(fd)


# Fixtures.


def shape_width(fixture, n):
    width = fixture["width"]
    return max(2, round(math.sqrt(n))) if width == "sqrt" else int(width)


def layer_deps(fixture, i, w):
    layer, pos = divmod(i, w)
    if layer == 0:
        return ["base"] if fixture.get("base") else []
    below = (layer - 1) * w
    offsets = range(w) if fixture["generator"] == "complete-bipartite" else range(fixture["out_degree"])
    return sorted({f"k{below + (pos + j) % w}" for j in offsets})


def issue(key, title, deps=()):
    return {"key": key, "title": title, "type": "task", "depends_on": list(deps)}


def manifest(fixture, n, w):
    """Layers of width w; every edge joins adjacent layers, so none is redundant. `base` adds a root
    that layer 0 depends on and `apex` an issue depending on every sink, so a traversal from either
    visits the whole layered graph; `spokes` adds a hub root and round(n * spokes) issues that depend
    only on it."""
    layered = [issue(f"k{i}", f"Fixture issue {i}", layer_deps(fixture, i, w)) for i in range(n)]
    depended = {d for item in layered for d in item["depends_on"]}
    spokes = round(n * fixture.get("spokes", 0))
    return (
        layered
        + ([issue("base", "Fixture base")] if fixture.get("base") else [])
        + ([issue("apex", "Fixture apex", (i["key"] for i in layered if i["key"] not in depended))] if fixture.get("apex") else [])
        + ([issue("hub", "Fixture hub")] if spokes else [])
        + [issue(f"s{i}", f"Fixture spoke {i}", ["hub"]) for i in range(spokes)]
    )


def roles(ids, n, w):
    """Command placeholders by role, stable across sizes."""
    mid = n // 2
    return {
        "top": ids[f"k{n - 1}"],
        "top_ancestor": ids[f"k{(n - 1) % w}"],
        "target": ids[f"k{mid}"],
        "target_title": f"Fixture issue {mid}",
        **{role: ids[role] for role in ("apex", "base", "hub") if role in ids},
    }


def tool(cmd, cwd, env, what, is_jit=True):
    """One setup step under STEP_CAP_SECONDS. A nonzero exit is jit's verdict (exit 1) unless the step
    is not jit or reports no disk space, which is the environment's (exit 75)."""
    try:
        done = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True, timeout=STEP_CAP_SECONDS)
    except subprocess.TimeoutExpired as err:
        raise Capped(f"{what} exceeded {STEP_CAP_SECONDS} s") from err
    if done.returncode != 0:
        message = f"{what}: {' '.join(map(str, cmd))} exited {done.returncode}: {done.stderr.strip()[:400]}"
        raise (EnvFault if not is_jit or ENOSPC.search(done.stderr) else Failure)(message)
    return done.stdout


def jsonl_replay(path, total, update):
    """Append replayed copies of the file's own records, each passed through update(record, k), until
    it holds `total` lines."""
    src = [json.loads(line) for line in path.read_bytes().splitlines() if line.strip()]
    with path.open("ab") as out:
        for k in range(total - len(src)):
            record = update(dict(src[k % len(src)]), k)
            out.write(json.dumps(record, separators=(",", ":"), ensure_ascii=False).encode() + b"\n")


def grow(repo, axis, total, target):
    """Grow one history axis to `total` records, replaying the fixture's own records under fresh ids."""
    jit_dir = repo / ".jit"
    if axis == "events":
        jsonl_replay(jit_dir / "events.jsonl", total, lambda rec, _: {**rec, "id": str(uuid.uuid4())})
    elif axis == "claims":
        seq_path = repo / ".git/jit/claims.seq"
        seq = int(seq_path.read_text())
        jsonl_replay(repo / ".git/jit/claims.jsonl", total, lambda rec, k: {**rec, "seq": seq + k + 1})
        seq_path.write_text(str(max_seq(repo)))
    elif axis == "gate-runs":
        (seed,) = sorted((jit_dir / "gate-runs").glob("*/*.json"))
        raw, record = seed.read_text(), json.loads(seed.read_text())
        others = sorted(p.stem for p in (jit_dir / "issues").glob("*.json") if p.stem != target)
        for k in range(total - 1):
            issue, run = others[k % len(others)], str(uuid.uuid4())
            (jit_dir / "gate-runs" / issue).mkdir(exist_ok=True)
            body = raw.replace(record["run_id"], run).replace(record["issue_id"], issue)
            (jit_dir / "gate-runs" / issue / f"{run}.json").write_text(body)
    else:
        raise Failure(f"unknown history axis {axis!r}")


def max_seq(repo):
    return max(json.loads(line)["seq"] for line in (repo / ".git/jit/claims.jsonl").read_bytes().splitlines() if line.strip())


class Fixture:
    """A validated repository at one size, restored from its pristine copy before a run whenever a
    mutating run left it dirty."""

    def __init__(self, path, roles):
        self.path, self.roles, self.dirty = path, roles, False
        self.pristine = path.with_name(path.name + ".pristine")
        rsync(path, self.pristine)

    def reset(self):
        if self.dirty:
            rsync(self.pristine, self.path)
            self.dirty = False


def rsync(src, dst):
    try:
        tool(["rsync", "-a", "--delete", f"{src}/", f"{dst}/"], None, None, "fixture snapshot", is_jit=False)
    except Capped as err:
        raise EnvFault(str(err)) from err


def build_fixture(binary, path, fixture, n, env):
    axis = fixture.get("grow", "issues")
    if fixture["generator"] not in ("layered", "complete-bipartite"):
        raise Failure(f"unknown shape generator {fixture['generator']!r}")
    issues = n if axis == "issues" else fixture["issues"]
    w = shape_width(fixture, issues)
    path.mkdir(parents=True)
    tool(["git", "init", "-q", "-b", "main", "."], path, env, "fixture git init", is_jit=False)
    tool(["git", "commit", "-q", "--allow-empty", "-m", "fixture"], path, env, "fixture git commit", is_jit=False)
    tool([binary, "init", "-q"], path, env, "fixture init")
    plan = path.parent / f"{path.name}.manifest.json"
    plan.write_text(json.dumps(manifest(fixture, issues, w)))
    ids = json.loads(tool([binary, "issue", "batch-create", "--from-json", plan, "--json"], path, env, "batch-create"))
    named = roles(ids["ids"], issues, w)
    target = named["target"]
    if gate := fixture.get("gate"):
        (path / ".jit" / "gates.toml").write_text(
            f'[[gates]]\nkey = "{gate}"\ntitle = "{gate}"\ndescription = "cost-slope fixture gate"\n'
            'stage = "postcheck"\nmode = "auto"\n'
            'checker = { type = "exec", command = "true", timeout_seconds = 300 }\n'
        )
        for args in (
            ["gate", "add", target, gate],
            ["gate", "evaluate", target, gate],
        ):
            tool([binary, *args], path, env, "fixture gate")
    for _ in range(fixture.get("claim_cycles", 0)):
        tool([binary, "claim", "acquire", target], path, env, "fixture claim")
        tool([binary, "claim", "release", target], path, env, "fixture claim")
    if axis != "issues":
        grow(path, axis, n, target)
    tool([binary, "validate"], path, env, f"fixture {path.name} validation")
    return Fixture(path, named)


class CappedFixture:
    """A fixture whose build or validation outran its cap; every size measured on it is capped."""

    def __init__(self, reason):
        self.reason = reason


def try_build_fixture(*args):
    try:
        return build_fixture(*args)
    except Capped as err:
        return CappedFixture(str(err))


# Scenarios.


def resolve(spec, shapes):
    """A declared scenario with its grown axis, N and class, which follow from its shape."""
    shape = shapes[spec["shape"]]
    axis = shape.get("grow", "issues")
    return {**spec, "axis": axis, "n": shape.get("n", SIZES[axis]), "class": "graph" if axis == "issues" else "history"}


def render(command, named, k, alternate):
    values = {**named, "alt": alternate[k % len(alternate)] if alternate else ""}
    return [part.format(**values) for part in command]


def measure_size(binary, fx, scn, repeats, cap, env, work):
    """Warm-up plus `repeats` runs, stopping at the first capped run. Returns the size's aggregate,
    an unexpected-exit error and the reason for a cap."""
    if isinstance(fx, CappedFixture):
        return unmeasured(True), None, fx.reason
    runs = []
    for k in range(repeats + 1):
        fx.reset()
        try:
            for prep in scn.get("prep", []):
                fx.dirty = True
                tool([binary, *render(prep, fx.roles, k, None)], fx.path, env, f"{scn['id']} prep")
        except Capped as err:
            return unmeasured(True), None, str(err)
        run = run_once(
            [binary, *render(scn["command"], fx.roles, k, scn.get("alternate"))],
            fx.path, {**env, **scn.get("env", {})}, cap, work / "stderr.txt",
        )
        fx.dirty = fx.dirty or scn.get("mutates", False)
        runs.append(run)
        if run["capped"] or run["exit"] != scn.get("expect_exit", 0):
            break
    measured = runs[1:] or runs
    unexpected = next((r for r in measured if not r["capped"] and r["exit"] != scn.get("expect_exit", 0)), None)
    error = None
    if unexpected:
        stderr = (work / "stderr.txt").read_text(errors="replace")
        if ENOSPC.search(stderr):
            raise EnvFault(f"{scn['id']}: out of disk space: {stderr.strip()[:300]}")
        lines = stderr.strip().splitlines()
        error = f"exit {unexpected['exit']}: {lines[0] if lines else ''}"[:300]
    size = aggregate(measured)
    return size, error, f"run exceeded {cap} s" if size["capped"] else None


def measure_scenario(binary, fixtures, scn, gate_time, env, work):
    """Both sizes of one scenario and its verdict; a capped or failing N skips 10N."""
    cls = CLASSES[scn["class"]]
    repeats, cap = cls["repeats"], cls["cap_seconds"]
    gated = cls["gated"] + ([m for m in TIME_METRICS if m not in cls["gated"]] if gate_time else [])
    at_n, error, cap_reason = measure_size(binary, fixtures[(scn["shape"], scn["n"])], scn, repeats, cap, env, work)
    at_ten_n = unmeasured(at_n["capped"])
    if not (at_n["capped"] or error):
        at_ten_n, error, cap_reason = measure_size(
            binary, fixtures[(scn["shape"], 10 * scn["n"])], scn, repeats, cap, env, work
        )
    return {
        "id": scn["id"],
        "axis": scn["axis"],
        "sizes": {"n": scn["n"], "ten_n": 10 * scn["n"]},
        "shape": scn["shape"],
        "command": scn["command"],
        "repeats": repeats,
        "cap_seconds": cap,
        "gated": gated,
        **judge(cls["thresholds"], gated, at_n, at_ten_n, error),
        "spread": {"n": at_n["spread"], "ten_n": at_ten_n["spread"]},
        "cap_reason": cap_reason,
        "error": error,
    }


def fixture_env(work):
    home = work / "home"
    home.mkdir(exist_ok=True)
    (work / "tmp").mkdir(exist_ok=True)
    identity = {"GIT_AUTHOR_NAME": "cost-slope", "GIT_AUTHOR_EMAIL": "cost-slope@localhost"}
    return {
        "PATH": os.environ.get("PATH", "/usr/bin:/bin"),
        "HOME": str(home),
        "XDG_CONFIG_HOME": str(home / ".config"),
        "TMPDIR": str(work / "tmp"),
        "LANG": "C.UTF-8",
        "JIT_AGENT_ID": "agent:cost-slope",
        "GIT_CONFIG_GLOBAL": "/dev/null",
        "GIT_CONFIG_NOSYSTEM": "1",
        **identity,
        "GIT_COMMITTER_NAME": identity["GIT_AUTHOR_NAME"],
        "GIT_COMMITTER_EMAIL": identity["GIT_AUTHOR_EMAIL"],
    }


def source_commit(root):
    head = subprocess.run(["git", "-C", root, "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
    dirty = subprocess.run(
        ["git", "-C", root, "status", "--porcelain", "--", "crates", "Cargo.toml", "Cargo.lock"],
        capture_output=True, text=True,
    ).stdout.strip()
    return head or None, bool(dirty)


def load1():
    return float(Path("/proc/loadavg").read_text().split()[0])


def summary_line(e):
    gated = ", ".join(f"{m} {e['metrics'][m]['ratio']} (<= {e['metrics'][m]['threshold']})" for m in e["gated"])
    advisory = ", ".join(f"{m} {e['metrics'][m]['ratio']}" for m in TIME_METRICS)
    marks = " ".join(filter(None, [e["cap_reason"] and f"capped: {e['cap_reason']} (ratio cap-bound)", e["error"]]))
    status = "enforced" if e["enforced"] else "reported"
    return f"{e['verdict'].upper():4} {status:8} {e['id']:28} {gated}; advisory {advisory} {marks}".rstrip()


def run(args):
    started = time.perf_counter()
    self_check()
    for name in ("git", "rsync"):
        if shutil.which(name) is None:
            raise EnvFault(f"{name} not found")
    proc_io()
    os.close(instruction_counter())
    baseline_path = Path(args.baseline or Path(args.root) / "dev/benchmarks/cost-slope/baseline.json")
    try:
        declared = json.loads(baseline_path.read_text())
        scenarios = [resolve(spec, declared["shapes"]) for spec in declared["scenarios"]]
    except (OSError, ValueError, KeyError) as err:
        raise Failure(f"baseline {baseline_path} unreadable: {err!r}") from err
    enforced = {s["id"] for s in scenarios if s["enforced"]}
    binary = str(Path(args.binary).resolve())
    load_before = load1()
    work = Path(args.work_dir or os.environ.get("TMPDIR", "/tmp")) / f"cost-slope-{os.getpid()}"
    work.mkdir(parents=True)
    try:
        env = fixture_env(work)
        keys = sorted({(s["shape"], n) for s in scenarios for n in (s["n"], 10 * s["n"])})
        with ThreadPoolExecutor(max_workers=min(8, os.cpu_count() or 1)) as pool:
            built = pool.map(lambda k: try_build_fixture(binary, work / f"{k[0]}-{k[1]}", declared["shapes"][k[0]], k[1], env), keys)
            fixtures = dict(zip(keys, built))
        fixture_seconds = time.perf_counter() - started
        entries = []
        for scn in scenarios:
            entry = measure_scenario(binary, fixtures, scn, args.gate_time, env, work)
            entry["enforced"] = entry["verdict"] == "pass" if args.write_baseline else entry["id"] in enforced
            entries.append(entry)
            print(summary_line(entry), file=sys.stderr, flush=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    # A new baseline only tightens: it is written when every scenario enforced before still passes.
    status = exit_status(entries, enforced)
    commit, dirty = source_commit(args.root) if args.build_seconds is not None else (None, None)
    runtime = time.perf_counter() - started
    document = {
        "commit": commit,
        "source_dirty": dirty,
        "binary_sha256": hashlib.sha256(Path(binary).read_bytes()).hexdigest(),
        "build_seconds": args.build_seconds,
        "runtime_seconds": round(runtime, 1),
        "fixture_seconds": round(fixture_seconds, 1),
        "host": {"cpus": os.cpu_count(), "load1_before": load_before, "load1_after": load1()},
        "gate_time": args.gate_time,
        "exit_status": status,
        "scenarios": entries,
    }
    text = json.dumps(document, indent=2) + "\n"
    if args.write_baseline and status == 0:
        verdicts = {e["id"]: e["enforced"] for e in entries}
        declared["scenarios"] = [{**spec, "enforced": verdicts[spec["id"]]} for spec in declared["scenarios"]]
        baseline_path.write_text(json.dumps({**declared, "measured": document}, indent=2) + "\n")
    elif args.write_baseline:
        print("cost-slope: baseline not written: an enforced scenario fails", file=sys.stderr)
    (Path(args.out).write_text(text) if args.out else sys.stdout.write(text))
    build = "prebuilt binary" if args.build_seconds is None else f"build {args.build_seconds:.1f} s"
    failed = sum(e["verdict"] != "pass" for e in entries)
    print(
        f"cost-slope: {build}; post-build runtime {runtime:.1f} s; {len(entries)} scenarios, "
        f"{sum(e['enforced'] for e in entries)} enforced, {failed} over threshold; exit {status}",
        file=sys.stderr,
    )
    return status


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--binary", required=True)
    parser.add_argument("--root", required=True, help="repository holding dev/benchmarks/cost-slope")
    parser.add_argument("--build-seconds", type=float)
    parser.add_argument("--baseline")
    parser.add_argument("--out")
    parser.add_argument("--work-dir")
    parser.add_argument("--write-baseline", action="store_true")
    parser.add_argument("--gate-time", action="store_true")
    try:
        return run(parser.parse_args())
    except EnvFault as err:
        print(f"cost-slope: environment cannot measure (exit 75): {err}", file=sys.stderr)
        return EX_TEMPFAIL
    except Failure as err:
        print(f"cost-slope: {err}", file=sys.stderr)
        return EX_FAIL
    except OSError as err:
        print(f"cost-slope: environment cannot measure (exit 75): {err}", file=sys.stderr)
        return EX_TEMPFAIL


if __name__ == "__main__":
    sys.exit(main())
