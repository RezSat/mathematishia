import shutil
import tempfile
import unittest
from pathlib import Path
from check_version import ROOT, validate

class VersionTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        paths = ["Cargo.lock", "CHANGELOG.md", "crates/python/pyproject.toml"]
        paths += [str(p.relative_to(ROOT)) for p in (ROOT / "crates").glob("*/Cargo.toml")]
        paths += [str(p.relative_to(ROOT)) for p in (ROOT / "docs/release/notes").glob("*.md")]
        for path in paths:
            dest = self.root / path
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / path, dest)
        self.version = validate(self.root)
    def test_valid_tag(self):
        self.assertEqual(validate(self.root, "v" + self.version), self.version)
    def test_reject_wrong_tag(self):
        with self.assertRaises(ValueError):
            validate(self.root, "v999.999.999")
    def test_reject_wrong_crate(self):
        p = self.root / "crates/cli/Cargo.toml"
        p.write_text(p.read_text().replace(f'version = "{self.version}"', 'version = "999.999.999"'), encoding="utf-8")
        with self.assertRaises(ValueError):
            validate(self.root)
    def test_reject_wrong_lock(self):
        p = self.root / "Cargo.lock"
        p.write_text(p.read_text().replace(f'name = "mathematishia-cli"\nversion = "{self.version}"', 'name = "mathematishia-cli"\nversion = "999.999.999"'), encoding="utf-8")
        with self.assertRaises(ValueError):
            validate(self.root)
    def test_reject_missing_notes(self):
        (self.root / "docs/release/notes" / f"{self.version}.md").unlink()
        with self.assertRaises(FileNotFoundError):
            validate(self.root)

if __name__ == "__main__":
    unittest.main()
