"""measure.py <repeats> <cwd> -- cmd...: per-run wall ms, user+sys ms, rchar bytes; prints medians and ranges as JSON."""
import json, os, subprocess, sys, time, statistics
def io():
    with open("/proc/self/io") as f:
        return dict((k, int(v)) for k, v in (l.split(": ") for l in f))
reps = int(sys.argv[1]); cwd = sys.argv[2]; cmd = sys.argv[sys.argv.index("--") + 1:]
rows = []
for _ in range(reps + 1):  # first run is a warmup
    before = io(); t0 = time.perf_counter()
    p = subprocess.Popen(cmd, cwd=cwd, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    _, status, ru = os.wait4(p.pid, 0)
    wall = (time.perf_counter() - t0) * 1000; after = io()
    rows.append((wall, (ru.ru_utime + ru.ru_stime) * 1000, after["rchar"] - before["rchar"], os.waitstatus_to_exitcode(status)))
rows = rows[1:]
def s(i):
    v = [r[i] for r in rows]; return {"median": round(statistics.median(v), 2), "min": round(min(v), 2), "max": round(max(v), 2)}
print(json.dumps({"cmd": " ".join(cmd[:4]), "n": reps, "wall_ms": s(0), "cpu_ms": s(1), "rchar": s(2), "exit": sorted({r[3] for r in rows})}))
