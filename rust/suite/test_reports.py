"""Exercise the reader against real host CSVs and simulated PS5Launcher events."""
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

from read_suite import validate, watch

REPORTS = Path(sys.argv.pop(1)) if __name__ == "__main__" and len(sys.argv) > 1 else None


@unittest.skipUnless(REPORTS, "Pass the reports directory from a Docker run")
class Reports(unittest.TestCase):
    def test_modes(self):
        for mode in ("detailed", "grouped", "silent"):
            data = validate(REPORTS / (mode + ".csv"))
            self.assertEqual((data["mode"], data["ok"]), (mode, 180))
        self.assertEqual(validate(REPORTS / "quick.csv")["ok"], 15)
        joined = validate(REPORTS / "join.csv")
        self.assertEqual(joined["failed"], [9])
        self.assertEqual(joined["skipped"], list(range(10, 181)))
        self.assertEqual(validate(REPORTS / "denied.csv")["failed"], [162])
        self.assertEqual(validate(REPORTS / "missed.csv")["missed"], [12])
        self.assertEqual(validate(REPORTS / "miss-group.csv")["missed"], [4])
        self.assertEqual(validate(REPORTS / "miss-summary.csv")["failed"], [4])

    def test_reject_unrelated_or_incomplete(self):
        source = REPORTS / "grouped.csv"
        with self.assertRaises(ValueError):
            validate(source, revision="0" * 40)
        lines = (REPORTS / "silent.csv").read_text().splitlines()
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "report.csv"
            for damaged in (lines[:-1], lines[:1]+lines[-15:], lines[:1] + lines[2:3] + lines[2:],
                            lines[:1] + [lines[1].replace(",ok,", ",failed,")] + lines[2:]):
                path.write_text("\n".join(damaged))
                with self.assertRaises(ValueError):
                    validate(path)

    @patch("read_suite.time.sleep")
    def test_monitor(self, sleep):
        source = REPORTS / "silent.csv"
        ref = validate(source)["ref"]
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            path = root / ("rust-suite-" + ref) / "report.csv"
            path.parent.mkdir()
            def get(host, url):
                if url.endswith("after=0"):
                    return {"events": [{"id": 1}]}
                if url.endswith("after=1"):
                    return {"events": [{"id": 2, "level": "info",
                                        "message": "suite.elf foi executado e já terminou."}]}
                path.write_bytes(source.read_bytes())
                return {"firmware": "test", "payloads": [{"name": "suite.elf", "state": "stopped"}]}
            self.assertEqual(watch(root, "mock", 1, get=get)["ok"], 180)
            # An old report and a stopped PID are insufficient.
            with patch("read_suite.time.monotonic", side_effect=[0, 0, 2]):
                with self.assertRaises(TimeoutError):
                    watch(root, "mock", 1, get=get)


if __name__ == "__main__":
    unittest.main()
