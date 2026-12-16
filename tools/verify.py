"""Verify problems: solution passes all tests, starter compiles (tests may fail).
Usage: python3 tools/verify.py [--sandbox NAME] [ID ...]   (IDs like 1 2 3 or ranges 1-20)"""
import os, sys, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from runner import run_tests, load_problems

REQUIRED = ["id", "slug", "title", "difficulty", "concepts", "description", "notes", "hints"]


def main():
    args = sys.argv[1:]
    sandbox = "verify"
    if "--sandbox" in args:
        i = args.index("--sandbox"); sandbox = args[i + 1]; del args[i:i + 2]
    ids = set()
    for a in args:
        if "-" in a:
            lo, hi = a.split("-"); ids.update(range(int(lo), int(hi) + 1))
        else:
            ids.add(int(a))
    bad = 0
    for p in load_problems():
        if ids and p["id"] not in ids:
            continue
        errs = [k for k in REQUIRED if not p.get(k)]
        if p.get("difficulty") not in ("easy", "medium", "hard"):
            errs.append("difficulty must be easy|medium|hard")
        if errs:
            print("FAIL %03d %s meta: %s" % (p["id"], p["dir"], errs)); bad += 1; continue
        r = run_tests(p["solution"], p["tests"], sandbox=sandbox, track=p["track"])
        if r["status"] != "passed" or len(r["tests"]) < 3:
            print("FAIL %03d %s solution: %s (%d tests)\n%s" % (p["id"], p["dir"], r["status"], len(r["tests"]), r["output"][-3000:])); bad += 1; continue
        s = run_tests(p["starter"], p["tests"], sandbox=sandbox, track=p["track"])
        if s["status"] == "compile_error" or s["status"] == "timeout":
            print("FAIL %03d %s starter: %s\n%s" % (p["id"], p["dir"], s["status"], s["output"][-3000:])); bad += 1; continue
        if s["status"] == "passed":
            print("FAIL %03d %s starter passes all tests without work" % (p["id"], p["dir"])); bad += 1; continue
        print("ok   %03d %-28s %-6s %d tests" % (p["id"], p["dir"], p["difficulty"], len(r["tests"])))
    print("\n%d failing" % bad)
    sys.exit(1 if bad else 0)


main()
