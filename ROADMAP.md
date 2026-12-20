# Roadmap

![Validation sequence](docs/assets/roadmap.svg)

1. Reproduce device loss on a controlled copy. Correlate the last successful frame, DRED breadcrumbs, resource lifetime, and queue completion. Add regressions for confirmed defects.
2. Measure paired real-frame runs at 1920×1080 Series X, DLSS Quality and Frame Generation off. The reference target is an average of at least 60 FPS and 1% low of at least 50 FPS on the RTX 4060 test host.
3. Compare image quality and gameplay behavior in matched city, traffic, weather, indoor and mission scenes. Preserve existing quality settings and user overrides.
4. Complete 15-minute smoke, one-hour normal, four-hour stress and eight-hour gameplay checks. Track memory growth, save integrity and device loss. Expand hardware validation to AMD, Intel and more NVIDIA generations.
5. Validate the desktop launcher and local reporting flow. Publish packages with matching source, checksums, build metadata, known issues and rollback instructions.

## Areas under review

| Area | Current scope |
| --- | --- |
| [Stability](docs/assets/stability-core.svg) | Queue completion, fence and resource lifetime checks |
| [Memory](docs/assets/memory-engine.svg) | Residency, transient aliasing, staging and commit pressure |
| [Shader translation](docs/assets/shader-pipeline.svg) | Timing, cache identity and wave32/wave64 validation |
| [CPU selection](docs/assets/adaptive-engine.svg) | Safe default, supported instruction sets and measured variants |

See the [master plan](MASTER_PLAN.md) for the full priority order, hardware targets and validation gates.
