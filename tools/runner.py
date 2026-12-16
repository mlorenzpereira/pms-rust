"""Shared Rust test runner: builds a crate from user code + tests and runs cargo test.
Track "core" is std only. Track "axum" adds axum/tokio/tower/serde (fetched once, then works offline)."""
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
AXUM_DEPS = """
[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["full"] }
tower = { version = "0.5", features = ["util"] }
http-body-util = "0.1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
"""
# Prepended to every axum test module so tests can call these helpers.
AXUM_TEST_PRELUDE = """    use axum::body::Body;
    use axum::http::{header, Method, Request, StatusCode};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn body_string(res: axum::response::Response) -> String {
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    async fn body_json(res: axum::response::Response) -> serde_json::Value {
        serde_json::from_str(&body_string(res).await).unwrap()
    }

    fn get(uri: &str) -> Request<Body> {
        Request::builder().uri(uri).body(Body::empty()).unwrap()
    }

    fn json_request(method: &str, uri: &str, value: serde_json::Value) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(value.to_string()))
            .unwrap()
    }

"""
_locks = {}
_locks_guard = threading.Lock()


def _lock(name):
    with _locks_guard:
        return _locks.setdefault(name, threading.Lock())


def ensure_sandbox(name, track="core"):
    if track == "axum":
        name += "-axum"
    d = os.path.join(ROOT, ".sandbox", name)
    os.makedirs(os.path.join(d, "src"), exist_ok=True)
    toml = CARGO_TOML + (AXUM_DEPS if track == "axum" else "")
    p = os.path.join(d, "Cargo.toml")
    if not os.path.exists(p) or open(p).read() != toml:
        open(p, "w").write(toml)
    return d


def build_source(code, tests, track="core"):
    prelude = AXUM_TEST_PRELUDE if track == "axum" else ""
    return code.rstrip() + "\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n" + prelude + "\n" + tests.rstrip() + "\n}\n"


TEST_LINE = re.compile(r"^test tests::(\S+) \.\.\. (ok|FAILED|ignored)", re.M)


def run_tests(code, tests, sandbox="web", timeout=None, track="core"):
    """Returns dict: status (passed|failed|compile_error|timeout), tests [{name,ok}], output."""
    d = ensure_sandbox(sandbox, track)
    timeout = timeout or (300 if track == "axum" else 60)
    with _lock(sandbox + track):
        open(os.path.join(d, "src", "lib.rs"), "w").write(build_source(code, tests, track))
        env = dict(os.environ, CARGO_TERM_COLOR="never", RUST_BACKTRACE="0")
        env["PATH"] = os.path.dirname(CARGO) + ":" + env.get("PATH", "")
        if track == "axum":  # share compiled dependencies across all axum sandboxes
            env["CARGO_TARGET_DIR"] = os.path.join(ROOT, ".sandbox", "axum-target")
        cmd = [CARGO, "test", "--offline", "--lib", "--", "--test-threads=4"]
        p = subprocess.Popen(cmd, cwd=d, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                             env=env, text=True, start_new_session=True)
        try:
            out, _ = p.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, signal.SIGKILL)
            out, _ = p.communicate()
            return {"status": "timeout", "tests": [], "output": out + "\n\nTimed out after %ss (infinite loop?)" % timeout}
        if track == "axum" and "--offline" in out and "test result" not in out:
            # crates not downloaded yet on this machine: fetch once online, then rerun
            subprocess.run([CARGO, "fetch"], cwd=d, env=env, capture_output=True, text=True, timeout=timeout)
            p = subprocess.Popen(cmd, cwd=d, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                 env=env, text=True, start_new_session=True)
            try:
                out, _ = p.communicate(timeout=timeout)
            except subprocess.TimeoutExpired:
                os.killpg(p.pid, signal.SIGKILL)
                out, _ = p.communicate()
                return {"status": "timeout", "tests": [], "output": out + "\n\nTimed out after %ss" % timeout}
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
        meta.setdefault("track", "core")
        out.append(meta)
    out.sort(key=lambda m: m["id"])
    return out
