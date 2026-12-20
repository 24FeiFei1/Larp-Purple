![Larp-Purple Windows x64](docs/assets/banner.svg)

# Larp-Purple

Larp-Purple is a Windows x64 compatibility runtime for Xbox Series GDK titles. It loads compatible x86-64 title code, maps GDK services to Windows, and translates graphics commands and shaders for Direct3D 12. It is a fork of [larp-more-better](https://git.gtahub.st/larp-more-better/larp-more-better), built on CuddlyBlanket's larp-frontier.

[Türkçe](README.tr.md) · [Windows preview](https://github.com/24FeiFei1/Larp-Purple/releases/tag/v0.7.0-purple.1) · [SHA-256](https://github.com/24FeiFei1/Larp-Purple/releases/download/v0.7.0-purple.1/SHA256SUMS.txt) · [Build and test](BUILDING.md) · [Benchmarks](BENCHMARKS.md) · [Compatibility](COMPATIBILITY.md) · [Changelog](CHANGELOG.md)

[![Stability workflow](https://github.com/24FeiFei1/Larp-Purple/actions/workflows/stability.yml/badge.svg?branch=main)](https://github.com/24FeiFei1/Larp-Purple/actions/workflows/stability.yml)

## Install on Windows

1. Start with a clean larp-more-better 0.7.0-hotfix2 distribution and a legally obtained title directory. See [compatibility and hardware requirements](COMPATIBILITY.md).
2. Back up your saves and copy the base installation into a separate test directory.
3. Download the Windows preview and compare its ZIP hash with the published checksum. Extract it into the test copy and keep the original installation for rollback.
4. Open `larp-launcher.exe`, select the title directory containing `MicrosoftGame.config` or the title executable, select an existing profile, and click **Play**.

The preview overlay requires the base distribution's runtime libraries and version metadata. Use `larp-launcher.exe --play --force-v3` to force the standard x86-64-v3 binary in a base folder that contains other CPU variants. Review the release notes before copying saves back. See [installation, package contents and rollback](docs/releases.md).

## Architecture

![Runtime architecture](docs/assets/architecture.svg)

| Area | Source |
| --- | --- |
| Runtime entry point and loading | [apps/larp](apps/larp), [larp-loader](crates/larp-loader), [larp-hle](crates/larp-hle) |
| Graphics, resource lifetime and synchronization | [larp-gpu](crates/larp-gpu) |
| Shader translation and pipeline storage | [larp-shader](crates/larp-shader), [larp-pipeline](crates/larp-pipeline) |
| Desktop launcher and settings | [launcher](launcher) |

## Results and limitations

The preview adds GPU lifetime and fence safety fixes and reduces temporary copies in pipeline storage. A cache record transfer microbenchmark on a Ryzen 5 5600G measured median times of 6.048 ms before and 3.008 ms after. See [the benchmark method and available runtime evidence](BENCHMARKS.md).

Extended gameplay, image comparisons, and the wider hardware matrix are still pending. Device loss under extended play remains under investigation. The [compatibility page](COMPATIBILITY.md) records tested hardware and known limitations, and the [roadmap](ROADMAP.md) tracks upcoming verification.

## Get help

If launch or rendering fails, record the build commit, exact error code, hardware, driver, profile, display settings and steps to reproduce. Generate local diagnostics with `bin\larp.exe zip-logs`, inspect them for private data, and check for an existing issue before posting. See [contribution guidelines](CONTRIBUTING.md), [troubleshooting](docs/troubleshooting-and-crashes.md) and [private security reporting](SECURITY.md).

## License and credits

Larp-Purple is licensed under [GPL-3.0-or-later](LICENSE). Use title files you are legally entitled to use. The project distributes its own code and notices. See [upstream credits and build lineage](CREDITS.md) and [third-party notices](packaging/frontier-launcher/THIRD-PARTY.txt).
