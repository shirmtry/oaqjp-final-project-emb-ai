"""Compatibility entry point for the Rust server."""
from pathlib import Path
import subprocess

if __name__ == "__main__":
    raise SystemExit(subprocess.call([
        "cargo", "run", "--locked", "--quiet", "--manifest-path",
        str(Path(__file__).resolve().with_name("Cargo.toml")),
    ]))
