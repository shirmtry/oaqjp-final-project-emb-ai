"""Use the existing Python import path with the Rust detector."""
import json
from pathlib import Path
import subprocess


def emotion_detector(text_to_analyze):
    """Return the five Watson scores and dominant emotion as a dictionary."""
    manifest = Path(__file__).resolve().parents[1] / "Cargo.toml"
    raw = subprocess.check_output(
        ["cargo", "run", "--locked", "--quiet", "--manifest-path", str(manifest), "--", "--json"],
        input=(text_to_analyze or "").encode("utf-8"),
    )
    return json.loads(raw)
