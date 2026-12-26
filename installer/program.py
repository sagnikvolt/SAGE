"""The program as other people get it, for both build.py and store.py."""
import os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
NAME = "SAGE"
FULL = "Sagnik Advanced Graphics Engine"
version = re.search(r'^version = "([\d.]+)"', open(os.path.join(ROOT, "Cargo.toml")).read(), re.M)[1]


def build():
    """Builds the `share` version and returns its path."""
    # The C runtime goes into the program, and the folder names of this PC stay out of it
    cargo = os.environ.get("CARGO_HOME") or os.path.expanduser(r"~\.cargo")
    flags = ["-Ctarget-feature=+crt-static", f"--remap-path-prefix={cargo}=cargo", f"--remap-path-prefix={ROOT}=src"]
    target = os.path.join(ROOT, "target", "share")
    subprocess.run(["cargo", "build", "--release", "--features", "share", "--target-dir", target], cwd=ROOT, check=True,
                   env={**os.environ, "CARGO_ENCODED_RUSTFLAGS": "\x1f".join(flags)})
    exe = os.path.join(target, "release", "sage.exe")
    data = open(exe, "rb").read()
    for text in (b"\\Users\\", "\\Users\\".encode("utf-16le"), b"VCRUNTIME140"):
        if text.lower() in data.lower():
            sys.exit(f"The program still contains {text!r}")
    return exe
