![Larp-Purple Windows x64](docs/assets/banner.svg)

# Larp-Purple

Larp-Purple runs compatible Xbox Series X|S games on Windows. Support and performance vary by game and PC. Use your own legally obtained game files.

Larp-Purple is an independent open-source project based on [larp-more-better](https://git.gtahub.st/larp-more-better/larp-more-better) and CuddlyBlanket’s larp-frontier.

[Türkçe](README.tr.md) · [Project website](https://24feifei1.github.io/Larp-Purple/en/) · [Windows downloads](https://github.com/24FeiFei1/Larp-Purple/releases) · [Build and test](BUILDING.md) · [Benchmarks](BENCHMARKS.md) · [Compatibility](COMPATIBILITY.md) · [Changelog](CHANGELOG.md)

[![Stability workflow](https://github.com/24FeiFei1/Larp-Purple/actions/workflows/stability.yml/badge.svg?branch=main)](https://github.com/24FeiFei1/Larp-Purple/actions/workflows/stability.yml)

## Install on Windows

1. Check the [system requirements and known issues](COMPATIBILITY.md). The current preview requires a clean larp-more-better 0.7.0-hotfix2 installation.
2. Back up your saves and copy that installation into a separate folder.
3. Download the Windows ZIP, check it against the release’s `SHA256SUMS.txt` and extract it into the folder you prepared.
4. Open `larp-launcher.exe`, choose the folder containing your game’s executable or `MicrosoftGame.config`, select a graphics preset and click **Play**.

Keep the original folder to roll back. If it includes other CPU builds, start the standard build with `larp-launcher.exe --play --force-v3`. [Full setup and rollback instructions](docs/releases.md).

## Architecture

![Runtime architecture](docs/assets/architecture.svg)

| Area | Source |
| --- | --- |
| Runtime entry point and loading | [apps/larp](apps/larp), [larp-loader](crates/larp-loader), [larp-hle](crates/larp-hle) |
| Graphics, resource lifetime and synchronization | [larp-gpu](crates/larp-gpu) |
| Shader translation and pipeline storage | [larp-shader](crates/larp-shader), [larp-pipeline](crates/larp-pipeline) |
| Desktop launcher and settings | [launcher](launcher) |

## Results and limitations

One 138-second test averaged **27.43 FPS** on a Ryzen 5 5600G and RTX 4060 at 1080p with frame generation off. The run covered the opening and an outdoor scene, and launcher checks overlapped the first few seconds. [Test results and settings](BENCHMARKS.md).

Extended gameplay, image comparisons, and the wider hardware matrix are still pending. Device loss under extended play remains under investigation. The [compatibility page](COMPATIBILITY.md) records tested hardware and known limitations, and the [roadmap](ROADMAP.md) tracks upcoming verification.

## Get help

If launch or rendering fails, record the build commit, exact error code, hardware, driver, profile, display settings and steps to reproduce. Generate local diagnostics with `bin\larp.exe zip-logs`, inspect them for private data, and check for an existing issue before posting. See [contribution guidelines](CONTRIBUTING.md), [troubleshooting](docs/troubleshooting-and-crashes.md) and [private security reporting](SECURITY.md).

## License and credits

Larp-Purple is licensed under [GPL-3.0-or-later](LICENSE). Use title files you are legally entitled to use. The project distributes its own code and notices. See [upstream credits and build lineage](CREDITS.md) and [third-party notices](packaging/frontier-launcher/THIRD-PARTY.txt).
