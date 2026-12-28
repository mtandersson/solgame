"""Run from the repository root with python3 scripts/test-library-licenses.py."""
import runpy
import tempfile
import unittest
from pathlib import Path

text = runpy.run_path(str(Path(__file__).with_name("library-licenses.py")))["text"]


class Notices(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.package = dict(manifest_path=str(self.root / "Cargo.toml"),
                            name="example", version="1", license="MIT", authors=["Example"])

    def test_supplemental_notices(self):
        (self.root / "licenses").mkdir()
        for name in ("LICENSE-MIT", "LICENSE-UNICODE", "NOTICE", "licenses/extra.txt"):
            (self.root / name).write_text(name)
        self.assertEqual(text(self.package), "LICENSE-MIT\n\nLICENSE-UNICODE\n\nNOTICE\n\nlicenses/extra.txt")

    def test_only_verified_fallback_versions(self):
        for name, version in (("accesskit", "0.25.2"), ("unic-common", "0.9.0"),
                              ("piet", "0.8.0"), ("xi-unicode", "0.3.0")):
            self.assertTrue(text(dict(self.package, name=name, version=version)))
            with self.assertRaises(SystemExit):
                text(dict(self.package, name=name))

    def test_notice_alone_is_not_a_licence(self):
        (self.root / "NOTICE").write_text("extra")
        with self.assertRaises(SystemExit):
            text(self.package)


if __name__ == "__main__":
    unittest.main()
