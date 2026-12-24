# Windows downloads, setup and rollback

Get the newest Windows ZIP from [Larp-Purple Releases](https://github.com/24FeiFei1/Larp-Purple/releases). Check the release notes for requirements and known issues. The ZIP filename tells you which setup steps to follow.

## Install

Back up your saves. To verify the ZIP, run `Get-FileHash -Algorithm SHA256 "C:\path\to\your-download.zip"` in PowerShell and compare the result with the release’s `SHA256SUMS.txt`.

- **Standalone ZIP**. Extract the entire archive into an empty permanent folder. Open larp-launcher.exe. The first Play installs Direct3D 12 if missing. To prepare it manually, run Setup.cmd while online. If Windows reports a missing Visual C++ runtime file, install the [Microsoft Visual C++ Redistributable (x64)](https://aka.ms/vc14/vc_redist.x64.exe).
- **Overlay ZIP (`-windows-x64.zip`)**. Follow the [archived setup instructions](#older-releases) for the matching 0.7.0-hotfix2 base.

Open `larp-launcher.exe`, choose the folder containing your game’s executable or `MicrosoftGame.config`, and click **Play**. For the first standalone launch, use the game’s own upscaler and leave Frame Generation off.

The package’s `BUILD.json` records its source and build settings. Its internal `SHA256SUMS.txt` lists hashes for the packaged files. [System requirements and known issues](../COMPATIBILITY.md) · [Build from source](../BUILDING.md).

## What Setup.cmd does

[Setup.cmd](../tools/Setup.cmd) downloads [Microsoft Direct3D 12 1.620.2](https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.620.2) from NuGet (about 34 MB). It checks the package and DLL against their expected SHA-256 values and verifies the DLL's digital signature. The runtime and license stay in `bin\D3D12` inside this installation. No administrator access or reboot is required.

Running setup again verifies the existing DLL. If verification fails, the script leaves that file alone. Extract a verified release into a new folder and retry. Keep your saves backed up.

The first launch can take longer while the graphics driver prepares pipelines. Keep **Fast** prewarm enabled and reuse the same installation folder on subsequent launches.

On a cold cache, some titles continue compiling pipelines while their first scene loads. The window can appear black or report “Not Responding” during this step. Check `logs/prewarm-progress.json` in the installation folder. A rising `done` count shows ongoing compilation. Turning prewarm off still leaves pipelines the title needs on demand. If progress stops and the game stays unresponsive, keep `logs/play.log.err` and the progress file when reporting the issue.

## NVIDIA DLSS and Frame Generation

The standalone ZIP includes SDL3. Close the game and select **Tools → Download Streamline** to install the production x64 files from [NVIDIA Streamline 2.14.16](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16). The launcher checks the archive digest and the NVIDIA signatures on the NGX DLLs. Reinstalling keeps the old folder as bin/streamline-backup-*. Review [NVIDIA’s SDK terms](https://github.com/NVIDIA-RTX/Streamline/blob/v2.14.16/external/ngx-sdk/license.txt) before installing. The separate DLSS 5 NR model is not part of this SDK.

If you see a missing `sl.interposer.dll` message, turn Frame Generation off until the Streamline files are installed. If the DLSS upscaler files are also missing, choose the game's own upscaler.

## Roll back

Close Larp-Purple and start your previous installation. Keep saves separate until you’ve checked that they load and decided which progress to keep.

## Older releases

[v0.7.0-purple.1](https://github.com/24FeiFei1/Larp-Purple/releases/tag/v0.7.0-purple.1) and [v0.7.0-purple.2](https://github.com/24FeiFei1/Larp-Purple/releases/tag/v0.7.0-purple.2) are Windows overlays for larp-more-better 0.7.0-hotfix2. Their release pages contain the original ZIPs, checksums and build information.

1. Copy the clean larp-more-better 0.7.0-hotfix2 base into a separate folder. Keep its libraries and `bin/version.json`.
2. Extract the verified Larp-Purple overlay into that copy and open `larp-launcher.exe`. If the base includes other CPU builds, use `larp-launcher.exe --play --force-v3` to start the standard build.

[larp-more-better releases](https://git.gtahub.st/larp-more-better/larp-more-better/releases) · [Upstream project credits](../CREDITS.md).
