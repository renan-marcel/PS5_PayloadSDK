"""Exercise the reader against real host CSVs and simulated PS5Launcher events."""
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

from read_suite import compare, validate, watch, report_ids, fetch_report

REPORTS = Path(sys.argv.pop(1)) if __name__ == "__main__" and len(sys.argv) > 1 else None


@unittest.skipUnless(REPORTS, "Pass the reports directory from a Docker run")
class Reports(unittest.TestCase):
    def test_comparison(self):
        healthy = validate(REPORTS / "grouped.csv")
        zero = validate(REPORTS / "zero.csv")
        ids = list(range(136, 141)) + [182]
        self.assertEqual(zero["issues"]["136"]["reason"], "MEMORY FAIL ZERO TOTAL")
        self.assertEqual(compare(zero, healthy)["new"], ids)
        self.assertEqual(compare(healthy, zero)["resolved"], ids)
        self.assertEqual(compare(zero, zero)["persistent"], ids)
        other = dict(zero, issues=dict(zero["issues"]))
        other["issues"]["136"] = dict(zero["issues"]["136"], reason="MEMORY FAIL SIZE")
        self.assertEqual(compare(other, zero)["changed"], [136])
        for name in ("silent", "quick"):
            with self.assertRaises(ValueError):
                compare(validate(REPORTS / (name + ".csv")), healthy)

    def test_capability_policy(self):
        source = REPORTS / "payload.csv"
        data = validate(source)
        self.assertEqual(data["unsupported"], list(range(136, 141)) + [182])
        self.assertEqual((data["ok"], data["failed"], data["skipped"]), (189, [], []))
        self.assertEqual(validate(REPORTS / "quick-payload.csv")["unsupported"], [182])
        self.assertEqual(validate(REPORTS / "title.csv")["ok"], 195)
        self.assertIn(136, validate(REPORTS / "noflex.csv")["failed"])
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "native.csv"
            path.write_text(source.read_text().replace(",payload", ",native"))
            with self.assertRaises(ValueError):
                validate(path)
            # A join failure after the memory steps must stay visible.
            late = [line.split(",") for line in source.read_text().splitlines()]
            for row in late[1:]:
                if row[4] == "180":
                    row[6], row[7], row[9] = "failed", "sent", "SYNC FAIL JOIN"
                elif int(row[4]) > 180:
                    row[6], row[9] = "skipped", "PULADA"
            path.write_text("\n".join(map(",".join, late)))
            data = validate(path)
            self.assertEqual((data["failed"], data["skipped"]), ([180], list(range(181, 196))))
            self.assertEqual(data["unsupported"], list(range(136, 141)))
            # Without a failure, a skipped capability step is still inconsistent.
            late[180][6], late[180][9] = "ok", ""
            path.write_text("\n".join(map(",".join, late)))
            with self.assertRaises(ValueError):
                validate(path)

    def test_modes(self):
        for mode in ("detailed", "grouped", "silent"):
            data = validate(REPORTS / (mode + ".csv"))
            self.assertEqual((data["mode"], data["ok"]), (mode, 195))
        self.assertEqual(validate(REPORTS / "quick.csv")["ok"], 15)
        zero = validate(REPORTS / "zero.csv")
        self.assertEqual(zero["failed"], [136])
        self.assertEqual(zero["skipped"], [137, 138, 139, 140, 182])
        joined = validate(REPORTS / "join.csv")
        self.assertEqual(joined["failed"], [9])
        self.assertEqual(joined["skipped"], list(range(10, 196)))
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

    def test_only_new_csv(self):
        class Server:
            def retrlines(self, cmd, callback):
                self.list_cmd = cmd
                callback("drwx------ 1 ps5 ps5 0 rust-suite-Aa1234")
                callback("drwx------ 1 ps5 ps5 0 other-rust-suite-Ab1234")
            def retrbinary(self, cmd, callback):
                self.read_cmd = cmd
                callback(b"example")
        ftp = Server()
        self.assertEqual(report_ids(ftp), {"Aa1234"})
        self.assertEqual(ftp.list_cmd, "LIST /user/temp")
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            with self.assertRaises(ValueError):
                fetch_report(ftp, root, "../foo")
            fetch_report(ftp, root, "Aa1234")
            self.assertEqual(ftp.read_cmd, "RETR /user/temp/rust-suite-Aa1234/report.csv")
            self.assertEqual((root / "rust-suite-Aa1234/report.csv").read_bytes(), b"example")
            with self.assertRaises(FileExistsError):
                fetch_report(ftp, root, "Aa1234")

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
                    return {"events": [{"id": 2, "level": "warning",
                                        "message": "suite.elf foi executado e já terminou."}]}
                path.write_bytes(source.read_bytes())
                return {"firmware": "test", "payloads": [{"name": "suite.elf", "state": "stopped"}]}
            self.assertEqual(watch(root, "mock", 1, get=get)["ok"], 195)
            # An old report and a stopped PID are insufficient.
            with patch("read_suite.time.monotonic", side_effect=[0, 0, 2]):
                with self.assertRaises(TimeoutError):
                    watch(root, "mock", 1, get=get)


if __name__ == "__main__":
    unittest.main()
