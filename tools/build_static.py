"""Bundle all problems (with solutions) into docs/problems.json for the GitHub Pages build."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from runner import load_problems, ROOT

KEYS = ("id", "slug", "title", "track", "difficulty", "concepts", "description", "notes", "hints", "starter", "tests", "solution")
items = [{k: p[k] for k in KEYS} for p in load_problems()]
json.dump(items, open(os.path.join(ROOT, "docs", "problems.json"), "w"), ensure_ascii=False)
print("wrote %d problems" % len(items))
