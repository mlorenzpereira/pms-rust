"""Shared Rust test runner: builds a std-only crate from user code + tests and runs cargo test."""
import os, re, shutil, signal, subprocess, threading

CARGO = shutil.which("cargo") or os.path.expanduser("~/.cargo/bin/cargo")
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CARGO_TOML = """[package]
name = "sandbox"
version = "0.1.0"
edition = "2021"

[lib]
path = "src/lib.rs"

[lints.rust]
dead_code = "allow"
unused = "allow"

[profile.test]
opt-level = 1
"""
_locks = {}
_locks_guard = threading.Lock()


def _lock(name):
    with _locks_guard:
        return _locks.setdefault(name, threading.Lock())


def ensure_sandbox(name):
    d = os.path.join(ROOT, ".sandbox", name)
    os.makedirs(os.path.join(d, "src"), exist_ok=True)
    p = os.path.join(d, "Cargo.toml")
    if not os.path.exists(p) or open(p).read() != CARGO_TOML:
        open(p, "w").write(CARGO_TOML)
    return d


def build_source(code, tests):
    return code.rstrip() + "\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n" + tests.rstrip() + "\n}\n"


TEST_LINE = re.compile(r"^test tests::(\S+) \.\.\. (ok|FAILED|ignored)", re.M)


def run_tests(code, tests, sandbox="web", timeout=60):
    """Returns dict: status (passed|failed|compile_error|timeout), tests [{name,ok}], output."""
    d = ensure_sandbox(sandbox)
    with _lock(sandbox):
        open(os.path.join(d, "src", "lib.rs"), "w").write(build_source(code, tests))
        env = dict(os.environ, CARGO_TERM_COLOR="never", RUST_BACKTRACE="0")
        env["PATH"] = os.path.dirname(CARGO) + ":" + env.get("PATH", "")
        cmd = [CARGO, "test", "--offline", "--lib", "--", "--test-threads=4"]
        p = subprocess.Popen(cmd, cwd=d, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                             env=env, text=True, start_new_session=True)
        try:
            out, _ = p.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, signal.SIGKILL)
            out, _ = p.communicate()
            return {"status": "timeout", "tests": [], "output": out + "\n\nTimed out after %ss (infinite loop?)" % timeout}
    results = [{"name": m.group(1), "ok": m.group(2) == "ok"} for m in TEST_LINE.finditer(out)]
    if not results and ("error[" in out or "error:" in out) and "test result" not in out:
        status = "compile_error"
    elif results and all(r["ok"] for r in results) and p.returncode == 0:
        status = "passed"
    else:
        status = "failed"
    return {"status": status, "tests": results, "output": out}


def load_problems():
    pdir = os.path.join(ROOT, "problems")
    out = []
    for name in sorted(os.listdir(pdir)):
        d = os.path.join(pdir, name)
        if not os.path.isfile(os.path.join(d, "meta.json")):
            continue
        import json
        try:
            meta = json.load(open(os.path.join(d, "meta.json")))
            for f in ("starter", "solution", "tests"):
                meta[f] = open(os.path.join(d, f + ".rs")).read()
            int(meta["id"])
        except Exception as e:  # half-written problem: skip instead of crashing everything
            print("skip %s: %s" % (name, e), file=__import__("sys").stderr)
            continue
        meta["dir"] = name
        out.append(meta)
    out.sort(key=lambda m: m["id"])
    return out
