# Benchmarks

## Measured results

The cache record transfer microbenchmark ran on a Ryzen 5 5600G with 128 MiB of input in 64 KiB records. The median of seven timed samples was 6.048 ms with an intermediate buffer clone and 3.008 ms when passing a slice directly. The benchmark isolates the memory copy path and excludes GPU execution and disk I/O. See [benchmark source](tools/pack-copy.rs) and [release notes](https://github.com/24FeiFei1/Larp-Purple/releases/tag/v0.7.0-purple.1).

![Cache record transfer microbenchmark](docs/assets/performance.svg)

A separate diagnostic capture of the opening cinematic used preview commit `1192e56` on a Ryzen 5 5600G, GeForce RTX 4060 8 GB, driver 621.47, Windows 11 and 16 GB RAM. It used 1920×1080 windowed output, Series X, DLSS Quality and Frame Generation off. DRED, GPU zone timing and VRAM logging were enabled. The log covered 29 report windows and 3,567 reported frames. Estimated FPS from summary windows was 23.66. The median of the 29 reported window P99 values was 62.7 ms. The capture did not contain per-frame intervals or a matched baseline. Use it for diagnosis of the opening sequence.

## Per-frame capture on 9ff3009

The next Windows release build recorded individual present intervals on the same test host. The Series X preset used windowed 1920×1080, DLSS Quality, frame generation off, fast prewarm and a copy of the compatible local cache. DRED, GPU zone timing and VRAM telemetry were off. The capture starts after the transition from loading to the opening sequence and includes a heavier outdoor section. Launcher smoke testing overlapped the early part of the run.

| Sample | Frames | Mean FPS | 1% low | 0.1% low | P95 ms | P99 ms | Worst ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Opening sequence, 138 seconds | 3,781 | 27.43 | 9.80 | 5.66 | 54.314 | 76.459 | 219.471 |
| Middle 56 seconds of that sequence | 1,769 | 31.65 | 17.15 | 10.48 | 38.211 | 46.731 | 106.493 |

There were 276 intervals over 50 ms across the longer sample. The two rows overlap. They show scene variability within a single run. The earlier preview used a different scene range and diagnostics, so these data cannot establish a speedup. The figures do not describe interactive gameplay or sustained performance.

The runtime reported its first deferred prewarm pause with 1,529 MiB of free physical memory and 6,866 MiB of remaining Windows commit. Commit headroom later fell below 2 GiB. With `LARP_SENDPREP=1`, all 202 one-second reports showed 0.0 split submissions per frame at the logger's precision. The option remains disabled by default. Shutdown completed normally and the original save hashes were unchanged. Audio output still needs independent verification.

## How to compare builds

1. Copy the title's saves and runtime settings to separate test directories. Record the build commit, driver, Windows version, CPU, GPU and RAM.
2. Compare the same scene, save, camera, preset, display mode, output resolution, upscaler and cache state. Run native and DLSS Quality separately. Keep Frame Generation off and check the runtime log.
3. Collect raw frame intervals. On source builds with interval capture, set `LARP_LOG=info` and `LARP_FRAME_INTERVALS=1`. Use [frame-report](tools/frame-report/README.md) with the same scene boundaries to report average FPS, lows and percentiles. Keep Debug Layer and DRED sessions separate from FPS comparisons.
4. Use three matched runs where possible. Report peak GPU memory and budget, system commit, compile times and cache state alongside timing. Collect GPU zone detail in a separate run if instrumentation changes frame time.
5. Compare rendered output with matching settings and record any visual differences. Report sustained gameplay test lengths and save verification separately.

For offline shader translation timing, use `larp translate --jobs 8 <title-directory>` and measure elapsed time with the same inputs and cache state. The explicit title directory is required. Keep offline compile measurements separate from rendered frame data.
