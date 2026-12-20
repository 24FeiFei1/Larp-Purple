import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import frame_report


class FrameTests(unittest.TestCase):
    def test_raw_batches_preserve_order_and_measure_slowest_frame_groups(self):
        raw = [100000] + [10000] * 989 + [50000] * 10
        rows = list(frame_report.windows([
            "2026-01-01T00:00:00Z times between presents over 1000 frames: median 10, 95th percentile 10, longest 100",
            f"present intervals in us: {raw}",
            "10 fps, 100 ms/frame, 100 draws/frame; dropped per frame: 0",
        ]))
        self.assertEqual(raw, rows[0]["intervals_us"])
        result = frame_report.summarize(rows)
        self.assertEqual(result["fps"], 95.33)
        self.assertEqual(result["intervals"]["low_1pct_fps"], 18.18)
        self.assertEqual(result["intervals"]["low_0_1pct_fps"], 10)
        self.assertEqual(result["intervals"]["p99_ms"], 50)
        self.assertIsNone(frame_report.interval_stats(rows + [{}]))
        self.assertIsNone(frame_report.interval_stats([{"intervals_us": [1000]}])["low_1pct_fps"])

    def test_reject_corrupt_or_repeated_batches(self):
        header = "2026-01-01T00:00:00Z times between presents over 2 frames: median 10, 95th percentile 10, longest 10"
        for batches in [("[1]",), ("[true,2]",), ("[0,4]",), ("[1,2]", "[1,2]")]:
            with self.assertRaises(ValueError):
                list(frame_report.windows([header] + ["present intervals in us: " + x for x in batches]))

    def test_window_p99_is_optional_and_separate_from_interval_changes(self):
        prefix = "2026-01-01T00:00:00Z times between presents over 3 frames: median 22, 95th percentile 23,"
        summary = "40 fps, 25 ms/frame, 100 draws/frame; dropped per frame: 0"
        lines = []
        for extra in [" 99th 26,", " 99th percentile 30,", ""]:
            lines.extend([prefix + extra + " longest 40; change: 99th 7", summary])
        rows = list(frame_report.windows(lines))
        self.assertEqual([r["p99"] for r in rows], [26, 30, None])
        self.assertEqual(frame_report.summarize(rows)["median_window_p99"], 28)
        self.assertEqual(frame_report.summarize(rows)["windows_with_p99"], 2)
        self.assertIsNone(frame_report.summarize(rows[-1:])["median_window_p99"])

    def test_weight_time_by_frames_and_keep_missing_zones_unknown(self):
        lines = [
            "2026-01-01T00:00:00Z times between presents over 10 frames: median 90, 95th percentile 120, longest 150",
            "10 fps, 100 ms/frame, 10 draws/frame; dropped per frame: 0",
            "card's time by what ran, per frame over 10 frames: graphics queue 23 ms",
            "2026-01-01T00:00:01Z times between presents over 30 frames: median 48, 95th percentile 60, longest 80",
            "20 fps, 50 ms/frame, 12 draws/frame; dropped per frame: 0",
            "card's time by what ran, per frame over 29 frames: graphics queue 40 ms",
            "2026-01-01T00:00:02Z times between presents over 2 frames: median 1, 95th percentile 2, longest 2",
        ]
        result = frame_report.summarize(list(frame_report.windows(lines)))
        self.assertEqual(result["frames"], 40)
        self.assertEqual(result["fps"], 16)
        self.assertEqual(result["median_window_p95"], 90)
        self.assertEqual(result["worst"], 150)
        self.assertEqual(result["gpu"], 23)
        self.assertEqual(result["coverage"]["gpu"], 1)
        self.assertIsNone(result["bvh"])
        self.assertEqual(result["dropped"], 0)

    def test_color_missing_and_mismatched_windows(self):
        header = "times between presents over 3 frames: median 22, 95th percentile 23, longest 24"
        lines = [
            "\x1b[2m2026-01-01T00:00:01Z\x1b[0m " + header,
            "40 fps, 25 ms/frame, 100 draws/frame; dropped per frame: 1",
            "card's time by what ran, per frame over 2 frames: graphics queue 21 ms",
            "2026-01-01T00:00:02Z " + header,
            "2026-01-01T00:00:03Z times between presents over 0 frames:",
        ]
        rows = list(frame_report.windows(lines))
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0]["utc"], "2026-01-01T00:00:01Z")
        self.assertIsNone(frame_report.summarize(rows)["gpu"])
        with self.assertRaises(ValueError):
            frame_report.summarize([])

    def test_offsets_midnight_fraction_and_exclusive_end(self):
        lines = []
        for stamp in [
            "2025-12-31T23:59:59.999999Z",
            "2025-12-31T21:00:00-03:00",
            "2026-01-01T05:30:00.249999+05:30",
            "2026-01-01T00:00:00.250Z",
        ]:
            lines.extend([
                stamp + " times between presents over 2 frames: median 1, 95th percentile 2, longest 2",
                "20 fps, 50 ms/frame, 12 draws/frame; dropped per frame: 0",
            ])
        start = frame_report.timestamp("2026-01-01T01:00:00+01:00")
        end = frame_report.timestamp("2025-12-31T21:00:00.25-03:00")
        rows = list(frame_report.windows(lines, start, end))
        self.assertEqual([r["utc"] for r in rows], [
            "2026-01-01T00:00:00Z", "2026-01-01T00:00:00.249999Z",
        ])
        self.assertEqual(frame_report.summarize(rows)["end"], rows[-1]["utc"])

    def test_reject_bad_log_timestamp(self):
        for stamp in ["2026-01-01T00:00:00", "bad", "2026-01-01T00:00:00+03:60"]:
            line = stamp + " times between presents over 2 frames: median 1, 95th percentile 2, longest 2"
            with self.subTest(stamp=stamp), self.assertRaisesRegex(ValueError, "line 1"):
                list(frame_report.windows([line]))

    def test_cli_rejects_invalid_intervals_before_writing(self):
        start = "2026-01-01T00:00:00Z"
        with tempfile.TemporaryDirectory() as folder:
            log = Path(folder) / "run.log"
            log.write_text("", encoding="utf-8")
            for end, message in [
                ("2026-01-01T01:00:00", "timestamp"),
                ("2026-02-30T01:00:00Z", "timestamp"),
                ("2026-01-01T01:00:00+01:00", "earlier"),
                ("2026-01-01T01:00:00+02:00", "earlier"),
            ]:
                with self.subTest(end=end):
                    result = subprocess.run(
                        [sys.executable, frame_report.__file__, log, start, end, Path(folder) / "out"],
                        capture_output=True, text=True,
                    )
                    self.assertEqual(result.returncode, 2)
                    self.assertIn(message, result.stderr)
            self.assertEqual(list(Path(folder).iterdir()), [log])


if __name__ == "__main__":
    unittest.main()
