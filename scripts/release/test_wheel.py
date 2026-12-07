"""Install the exact built wheel in a clean venv and run package regressions."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile
import venv

def main(directory, version):
    wheels = list(Path(directory).resolve().glob("*.whl"))
    if len(wheels) != 1:
        raise ValueError(f"expected exactly one wheel, got {wheels}")
    tests = Path("crates/python/tests").resolve()
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        venv.EnvBuilder(with_pip=True).create(root / "env")
        py = root / "env" / ("Scripts/python.exe" if os.name == "nt" else "bin/python")
        def run(*args):
            subprocess.run([str(py), *args], cwd=root, check=True)
        run("-m", "pip", "install", "--no-index", "--no-deps", str(wheels[0]))
        run("-m", "pip", "check")
        run("-c", "from importlib.metadata import version; import mathematishia as m; from fractions import Fraction; import sys; assert version('mathematishia') == sys.argv[1]; assert m.expression('1/2+1/3') == '5/6'; assert m.solve('2*x+4=10','x').value == Fraction(3)", version)
        run("-m", "unittest", "discover", "-s", str(tests), "-v")

if __name__ == "__main__":
    main(*sys.argv[1:])
