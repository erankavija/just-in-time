"""grow.py <repo> <axis> <target>: grow one history axis by replaying existing records under fresh ids.
events: .jit/events.jsonl to <target> lines; gate-runs: <target> run records spread over every issue;
claims: .git/jit/claims.jsonl to <target> lines, advancing claims.seq."""
import json, os, sys, uuid, glob
repo, axis, target = sys.argv[1], sys.argv[2], int(sys.argv[3])
if axis == "events":
    path = f"{repo}/.jit/events.jsonl"
    src = [l for l in open(path, "rb").read().splitlines() if l.strip()]
    with open(path, "ab") as out:
        for k in range(target - len(src)):
            rec = json.loads(src[k % len(src)]); rec["id"] = str(uuid.uuid4())
            out.write(json.dumps(rec, separators=(",", ":"), ensure_ascii=False).encode() + b"\n")
elif axis == "gate-runs":
    seed = glob.glob(f"{repo}/.jit/gate-runs/*-*/*.json")[0]
    raw = open(seed).read(); rec = json.loads(raw)
    issues = sorted(os.path.basename(p)[:-5] for p in glob.glob(f"{repo}/.jit/issues/*.json"))
    have = len(glob.glob(f"{repo}/.jit/gate-runs/*-*/*.json"))
    for k in range(target - have):
        iid = issues[k % len(issues)]; rid = str(uuid.uuid4())
        body = raw.replace(rec["run_id"], rid).replace(rec["issue_id"], iid)
        os.makedirs(f"{repo}/.jit/gate-runs/{iid}", exist_ok=True)
        open(f"{repo}/.jit/gate-runs/{iid}/{rid}.json", "w").write(body)
elif axis == "claims":
    path = f"{repo}/.git/jit/claims.jsonl"
    src = [l for l in open(path, "rb").read().splitlines() if l.strip()]
    seq = int(open(f"{repo}/.git/jit/claims.seq").read())
    with open(path, "ab") as out:
        for k in range(target - len(src)):
            rec = json.loads(src[k % len(src)]); seq += 1; rec["seq"] = seq
            out.write(json.dumps(rec, separators=(",", ":"), ensure_ascii=False).encode() + b"\n")
    open(f"{repo}/.git/jit/claims.seq", "w").write(str(seq))
