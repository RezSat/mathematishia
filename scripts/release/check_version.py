"""Fail closed on divergent release metadata and noncanonical release tags."""
from pathlib import Path
import os
import re
import tomllib

ROOT = Path(__file__).resolve().parents[2]
CRATES = ("mathema", "frontend", "kernel", "cli", "python")
SEMVER = re.compile(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")

def validate(root=ROOT, tag=None):
    python = tomllib.loads((root / "crates/python/pyproject.toml").read_text(encoding="utf-8"))["project"]
    version = python["version"]
    if python["name"] != "mathematishia" or not SEMVER.fullmatch(version):
        raise ValueError("expected mathematishia and canonical X.Y.Z version")
    packages = [tomllib.loads((root / "crates" / crate / "Cargo.toml").read_text(encoding="utf-8"))["package"] for crate in CRATES]
    lock = tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))["package"]
    for package in packages:
        matches = [item["version"] for item in lock if item["name"] == package["name"] and "source" not in item]
        if package["version"] != version or matches != [version]:
            raise ValueError(f"version mismatch: {package['name']}")
    if tag is not None and tag != "v" + version:
        raise ValueError(f"tag {tag!r} does not match v{version}")
    changelog = (root / "CHANGELOG.md").read_text(encoding="utf-8")
    if not re.search(r"(?m)^## \[" + re.escape(version) + r"\](?: - .+)?$", changelog):
        raise ValueError("missing version-specific changelog entry")
    if not (root / "docs/release/notes" / f"{version}.md").read_text(encoding="utf-8").strip():
        raise ValueError("empty release notes")
    return version

if __name__ == "__main__":
    tag = os.environ.get("GITHUB_REF_NAME") if os.environ.get("GITHUB_REF_TYPE") == "tag" else None
    version = validate(tag=tag)
    print(version)
    if output := os.environ.get("GITHUB_OUTPUT"):
        with open(output, "a", encoding="utf-8") as stream:
            stream.write(f"version={version}\n")
