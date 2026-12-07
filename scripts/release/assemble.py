"""Validate platform coverage and version; assemble immutable release assets."""
from pathlib import Path
import hashlib
import shutil
import sys
from packaging.utils import parse_wheel_filename, parse_sdist_filename
from packaging.version import Version

TARGETS = {
    "x86_64-unknown-linux-gnu": ("manylinux_2_28_x86_64", ".tar.gz"),
    "aarch64-unknown-linux-gnu": ("manylinux_2_28_aarch64", ".tar.gz"),
    "x86_64-apple-darwin": ("macosx_", ".tar.gz"),
    "aarch64-apple-darwin": ("macosx_", ".tar.gz"),
    "x86_64-pc-windows-msvc": ("win_amd64", ".zip"),
}

def assemble(version, pypi=Path("pypi-dist"), github=Path("github-dist")):
    expected = {f"mathematishia-{version}-{t}{ext}" for t, (_, ext) in TARGETS.items()}
    if {p.name for p in github.iterdir()} != expected:
        raise ValueError("unexpected or missing CLI archive")
    wheels = sorted(pypi.glob("*.whl"))
    sdists = list(pypi.glob("*.tar.gz"))
    if len(wheels) != 5 or len(sdists) != 1 or len(list(pypi.iterdir())) != 6:
        raise ValueError("expected exactly five wheels and one sdist")
    found = set()
    for path in wheels:
        name, ver, _, tags = parse_wheel_filename(path.name)
        if name != "mathematishia" or ver != Version(version):
            raise ValueError(f"wrong wheel metadata: {path.name}")
        if any(t.interpreter != "cp310" or t.abi != "abi3" for t in tags):
            raise ValueError(f"unexpected ABI: {path.name}")
        platforms = {t.platform for t in tags}
        matched = []
        for target, (platform, _) in TARGETS.items():
            if platform == "macosx_":
                arch = "arm64" if target.startswith("aarch64") else "x86_64"
                ok = any(p.startswith(platform) and p.endswith("_" + arch) for p in platforms)
            else:
                ok = platform in platforms
            if ok:
                matched.append(target)
        if len(matched) != 1 or matched[0] in found:
            raise ValueError(f"duplicate or unexpected platform: {path.name}")
        found.add(matched[0])
    if found != set(TARGETS):
        raise ValueError("missing wheel platform")
    name, ver = parse_sdist_filename(sdists[0].name)
    if name != "mathematishia" or ver != Version(version):
        raise ValueError("wrong sdist metadata")
    for path in sorted(pypi.iterdir()):
        shutil.copy2(path, github / path.name)
    entries = sorted(github.iterdir())
    (github / "SHA256SUMS").write_text("".join(f"{hashlib.sha256(p.read_bytes()).hexdigest()}  {p.name}\n" for p in entries), encoding="ascii")
    print(f"Verified {len(entries)} release assets")

if __name__ == "__main__":
    assemble(sys.argv[1])
