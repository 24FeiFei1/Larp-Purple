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

## Comparison with hotfix2

These runs used the same Windows 11 PC listed above, the same copied save, the Series X preset, 1080p windowed output and DLSS Quality. Frame Generation was off. FPS is the count of title presents divided by elapsed time after the loading transition. The opening sequence was aligned by elapsed time and drawing activity, without frame-level synchronization.

| Settings | Original hotfix2 | Larp-Purple |
| --- | ---: | ---: |
| Existing defaults, 26 report windows | 30.02 FPS | 28.60 FPS |
| Automatic texture thinning disabled on both, 17 matched windows | 31.22 FPS | 32.25 FPS |

The defaults trial compared the published Purple.2 runtime. The second trial used the post-prewarm benchmark input build with automatic texture thinning disabled for both engines. A background build overlapped part of the second capture. The results point in different directions and do not establish an FPS gain. In the second trial, process CPU use averaged about 8.9 of 12 logical processors on both builds. Windows commit headroom fell below 1 GiB on both.

Three game tests did not justify enabling experimental GPU paths. The command list coalescing trial fell from 29.52 to 26.99 FPS in five matched windows. The discard barrier merge measured 31.76 versus 31.79 FPS across 15 matched windows. Disabling the Reflex CPU sleep measured 28.51 versus 31.72 FPS and raised the median reported driver latency from 55 to 99 ms. Those settings remain at their current defaults.

## Cold startup and Frame Generation on v0.7.1

A fresh standalone installation on the same RTX 4060 PC reached the title's first-run screens at 1920×1080 with Frame Generation off. With an isolated cache and prewarm disabled, the first world transition still went at least 60 seconds without starting a frame. The shader progress count continued to rise, the NVIDIA pipeline compiler was active, and Windows commit headroom fell to 3,611 MiB. The front-end window reported “Not Responding” during that interval.

A 1280×720 trial with DLSS Performance and 2× Frame Generation requested remained at the opening screen, where Streamline reported that it was paused. A subsequent 1920×1080 trial with DLSS Balanced and 2× Frame Generation requested reached the loading artwork and continued compiling. The runtime reported Series X for both. Neither produced a comparable gameplay sample. Opening-screen FPS and requested multipliers are excluded from the benchmark results.

Repeating the 1080p test with a copy of the compatible local cache reached the rendered opening sequence. The startup pause remained visible while the driver recreated pipeline objects from cached blobs. In one 31-second excerpt across six reports the engine rendered about **24.8 FPS**, peaking at **33.2 FPS** over one five-second window. All 30 Streamline reports in that excerpt showed 2.00 presents per real frame. That gives an estimated **49.6 FPS average and 66.4 FPS peak including generated frames** for the excerpt. These are estimates from engine and Streamline telemetry, with a warm cache and no paired Frame Generation off run for this excerpt.

## How to compare builds

1. Copy the title's saves and runtime settings to separate test directories. Record the build commit, driver, Windows version, CPU, GPU and RAM.
2. Compare the same scene, save, camera, preset, display mode, output resolution, upscaler and cache state. Run native and DLSS Quality separately. Keep Frame Generation off and check the runtime log.
3. Collect raw frame intervals. On source builds with interval capture, set `LARP_LOG=info` and `LARP_FRAME_INTERVALS=1`. Use [frame-report](tools/frame-report/README.md) with the same scene boundaries to report average FPS, lows and percentiles. Keep Debug Layer and DRED sessions separate from FPS comparisons.
4. Use three matched runs where possible. Report peak GPU memory and budget, system commit, compile times and cache state alongside timing. Collect GPU zone detail in a separate run if instrumentation changes frame time.
5. Compare rendered output with matching settings and record any visual differences. Report sustained gameplay test lengths and save verification separately.

For offline shader translation timing, use `larp translate --jobs 8 <title-directory>` and measure elapsed time with the same inputs and cache state. The explicit title directory is required. Keep offline compile measurements separate from rendered frame data.
