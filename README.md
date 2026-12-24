![Larp-Purple Windows x64](docs/assets/banner.svg)

# Larp-Purple

Larp-Purple runs compatible Xbox Series X|S games on Windows. Support and performance vary by game and PC. Use your own legally obtained game files.

Larp-Purple is an independent open-source project. [Upstream project credits](CREDITS.md).

[Türkçe](README.tr.md) · [Project website](https://24feifei1.github.io/Larp-Purple/) · [Windows downloads](https://github.com/24FeiFei1/Larp-Purple/releases) · [Build and test](BUILDING.md) · [Benchmarks](BENCHMARKS.md) · [Compatibility](COMPATIBILITY.md) · [Changelog](CHANGELOG.md)

[![Stability workflow](https://github.com/24FeiFei1/Larp-Purple/actions/workflows/stability.yml/badge.svg?branch=main)](https://github.com/24FeiFei1/Larp-Purple/actions/workflows/stability.yml)

Set your graphics and HDR preferences, back up saves, and gather launch diagnostics from one Windows launcher. The standalone package uses verified Direct3D 12 setup, and the source builds on GitHub Actions. [Windows clean install](https://github.com/24FeiFei1/Larp-Purple/actions/workflows/release-smoke.yml) · [Windows build](https://github.com/24FeiFei1/Larp-Purple/actions/workflows/windows-build.yml)

[![Larp-Purple launcher graphics, display and diagnostics tour](https://github.com/24FeiFei1/Larp-Purple/releases/download/v0.7.1/launcher-tour-poster.png)](https://github.com/24FeiFei1/Larp-Purple/releases/download/v0.7.1/launcher-tour.gif)

[Launcher tour](https://github.com/24FeiFei1/Larp-Purple/releases/download/v0.7.1/launcher-tour.gif) · [Measured hotfix2 comparison](BENCHMARKS.md#comparison-with-hotfix2)

[Explore the interactive Larp-Purple intro](https://24feifei1.github.io/Larp-Purple/#media) · [Benchmarks](BENCHMARKS.md)

## Install on Windows

Download the newest Windows ZIP from [GitHub Releases](https://github.com/24FeiFei1/Larp-Purple/releases). Back up your saves and check the ZIP against the release’s `SHA256SUMS.txt`.

- **Standalone ZIP**. Extract outside Temp and open larp-launcher.exe. The first Play downloads Microsoft Direct3D 12 from NuGet (34 MB) if missing. Setup.cmd remains available for manual installation. For NVIDIA DLSS and Frame Generation, select **Tools → Download Streamline** (276 MB).
- **`-windows-x64.zip`**. Copy the matching 0.7.0-hotfix2 base into a separate folder and extract the ZIP into that copy. [Archived setup instructions](docs/releases.md#older-releases).

Open `larp-launcher.exe`, select the folder with your game’s executable or `MicrosoftGame.config`, and click **Play**. [System requirements and known issues](COMPATIBILITY.md) · [Full setup and rollback instructions](docs/releases.md).

## Saves and pipelines in 0.8.2

Extract the standalone ZIP outside Temp. Select the game first, then open **Tools → Save manager**. **Choose save location** copies the current title to <code>folder/data/title-ID/saves</code>. The original stays in place. If the destination already contains saves, choose another folder or use **Import from folder**. Keep lmb.toml when upgrading an existing installation. After a clean install, select your previous storage folder before playing.

Enable **Back up before play** for a snapshot when progress has changed. Backups stay until you remove them. Restore keeps the previous state as a separate backup. Use **Open backups** to copy snapshots to another drive.

**Tools → Shaders & pipelines** displays the active paths. The default cache lives under %LOCALAPPDATA%\\Larp-Purple. Use **Choose pipeline folder** to set a separate location and **Open pipelines** to inspect it. Reset to default follows the game settings or the shader cache again. The old pipeline files stay in place. Clearing the shader cache requires recompilation.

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
