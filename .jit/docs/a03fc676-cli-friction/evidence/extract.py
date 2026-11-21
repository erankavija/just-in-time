"""Extract jit CLI invocations and their outcomes from Claude and Codex transcripts.

Usage: python3 -I extract.py OUT.jsonl FILE...
Emits one record per tool call whose command invokes `jit`, with a failure flag.
"""
import json, re, sys

JIT = re.compile(r"(?:^|[\s;&|(`$])jit\s+(?:-{1,2}[a-z][\w-]*|[a-z][a-z-]*)", re.M)
FAIL = re.compile(
    r"(^error:|\nerror:|Error:|unrecognized subcommand|unexpected argument|"
    r"invalid value|required arguments were not provided|Usage: jit|jq: error|"
    r"Cannot index|Cannot iterate|Traceback|KeyError|TypeError|"
    r"not found|No such|unknown|does not exist)", re.I)


def text_of(c):
    if isinstance(c, str):
        return c
    if isinstance(c, list):
        return "\n".join(text_of(x.get("text", x.get("content", ""))) if isinstance(x, dict) else str(x) for x in c)
    return str(c)


def claude(path):
    uses = {}
    for line in open(path, errors="replace"):
        try:
            d = json.loads(line)
        except ValueError:
            continue
        m = d.get("message")
        if not isinstance(m, dict) or not isinstance(m.get("content"), list):
            continue
        for x in m["content"]:
            if x.get("type") == "tool_use" and x.get("name") == "Bash":
                cmd = x.get("input", {}).get("command", "")
                if JIT.search(cmd):
                    uses[x["id"]] = (d.get("timestamp"), cmd)
            elif x.get("type") == "tool_result" and x.get("tool_use_id") in uses:
                ts, cmd = uses.pop(x["tool_use_id"])
                out = text_of(x.get("content"))
                err = bool(x.get("is_error"))
                yield ts, cmd, out, err


EXIT = re.compile(r'\\?"exit_code\\?"\s*:\s*(-?\d+)')


def codex(path):
    calls = {}
    for line in open(path, errors="replace"):
        try:
            d = json.loads(line)
        except ValueError:
            continue
        p = d.get("payload")
        if not isinstance(p, dict):
            continue
        t = p.get("type")
        if t in ("custom_tool_call", "function_call"):
            cmd = p.get("input") or p.get("arguments") or ""
            if not isinstance(cmd, str):
                cmd = json.dumps(cmd)
            if JIT.search(cmd):
                calls[p.get("call_id")] = (d.get("timestamp"), cmd)
        elif t in ("custom_tool_call_output", "function_call_output") and p.get("call_id") in calls:
            ts, cmd = calls.pop(p["call_id"])
            out = text_of(p.get("output"))
            codes = [int(c) for c in EXIT.findall(out)]
            err = any(c != 0 for c in codes)
            yield ts, cmd, out, err


def main():
    out = open(sys.argv[1], "w")
    for path in sys.argv[2:]:
        gen = codex if "/.codex/" in path else claude
        try:
            for ts, cmd, res, err in gen(path):
                fail = err or bool(FAIL.search(res[:4000]))
                helpcall = "--help" in cmd or " help" in cmd
                out.write(json.dumps({
                    "file": path, "ts": ts, "fail": fail, "is_error": err, "help": helpcall,
                    "cmd": cmd[:1200], "out": res[:1500],
                }) + "\n")
        except OSError:
            pass


main()
