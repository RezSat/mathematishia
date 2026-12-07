"""Package a native CLI and execute the unpacked binary before upload."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

def main(version, target):
    suffix = ".exe" if "windows" in target else ""
    binary = "mathematishia" + suffix
    source = Path("target") / target / "release" / binary
    output = Path("cli-dist").resolve()
    output.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        stage = Path(tmp) / "stage"
        stage.mkdir()
        shutil.copy2(source, stage / binary)
        for name in ("LICENSE", "README.md", "CAPABILITIES.md", "CHANGELOG.md"):
            shutil.copy2(name, stage / name)
        archive = shutil.make_archive(str(output / f"mathematishia-{version}-{target}"),
                                      "zip" if suffix else "gztar", stage)
        unpacked = Path(tmp) / "unpacked"
        shutil.unpack_archive(archive, unpacked)
        executable = unpacked / binary
        if not suffix:
            assert os.access(executable, os.X_OK), "archive lost executable permission"
        def run(*args):
            return subprocess.check_output([str(executable), *args], text=True).strip()
        assert run("--version") == f"mathematishia {version}"
        assert run("expr", "1/2+1/3") == "expression: 5/6"
        assert "Usage:" in run("--help")
        invalid = subprocess.run([str(executable), "invalid-command"], capture_output=True)
        assert invalid.returncode == 2
        print(archive)

if __name__ == "__main__":
    main(*sys.argv[1:])
