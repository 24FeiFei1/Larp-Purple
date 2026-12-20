# Compare frame timing windows

Run with Python 3.9 or newer. Give the log, a start (inclusive), an end
(exclusive) and a new output stem. Use the same scene and settings for each run.

    python frame_report.py run.log 2026-01-01T09:00:00-03:00 2026-01-01T12:02:00Z sample
    python -m unittest

This example selects two minutes starting at noon UTC. Both boundaries and
the presentation summary timestamps must include `Z` or a numeric offset
such as `+05:30`. Fractions of a second may contain up to six digits. The
tool compares instants in UTC and writes UTC timestamps ending in `Z`.
It rejects missing offsets, invalid timestamps and empty or reversed intervals.

The CSV keeps individual reports, selected by the timestamp of the presentation
summary. The host prints the final second of each report. Without raw samples,
FPS is an estimate weighted by report frame count. The JSON also gives
the median of window P95 values and the largest reported interval. A full-run P95 cannot be
reconstructed from window percentiles. Boundaries select whole reports.

Optional GPU columns need LARP_CARD_TIMES=1 and a matching frame count.
The logger lists only the heaviest zones. A missing zone stays unknown and
coverage counts reports containing each metric. Queue waits may overlap.

Set `LARP_LOG=info` and `LARP_FRAME_INTERVALS=1` before launch for exact
interval statistics in complete reports. Select a single scene with frame
generation disabled. Verify the mode in the runtime log and pass
`--frame-generation off`. No FPS multiplier is applied. The CSV keeps
chronological microseconds for each report. The JSON `intervals` field
uses all selected samples for FPS and nearest-rank P95/P99. Lows are
the reciprocal mean duration of the slowest 1% or 0.1% rounded up to
whole frames. They require at least 100 or 1,000 intervals respectively.
Missing batches suppress the combined result. Corrupt batches fail parsing.
