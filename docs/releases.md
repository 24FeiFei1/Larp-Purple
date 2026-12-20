# Windows downloads, setup and rollback

Get the newest Windows ZIP from [Larp-Purple Releases](https://github.com/24FeiFei1/Larp-Purple/releases). Check the release notes for requirements and known issues. The ZIP filename tells you which setup steps to follow.

## Install

Back up your saves. To verify the ZIP, run `Get-FileHash -Algorithm SHA256 "C:\path\to\your-download.zip"` in PowerShell and compare the result with the release’s `SHA256SUMS.txt`.

- **Standalone ZIP (`-windows-x64-standalone.zip`)**. Extract it into an empty folder. If Windows reports a missing Visual C++ runtime file, install the [Microsoft Visual C++ Redistributable (x64)](https://aka.ms/vc14/vc_redist.x64.exe).
- **Overlay ZIP (`-windows-x64.zip`)**. Follow the [archived setup instructions](#older-releases) for the matching 0.7.0-hotfix2 base.

Open `larp-launcher.exe`, choose the folder containing your game’s executable or `MicrosoftGame.config`, and click **Play**. For the first standalone launch, use the game’s own upscaler and leave Frame Generation off.

The package’s `BUILD.json` records its source and build settings. Its internal `SHA256SUMS.txt` lists hashes for the packaged files. [System requirements and known issues](../COMPATIBILITY.md) · [Build from source](../BUILDING.md).

## Roll back

Close the preview and start your previous installation. Keep preview saves separate until you’ve checked that they load and decided which progress to keep.

## Older releases

[v0.7.0-purple.1](https://github.com/24FeiFei1/Larp-Purple/releases/tag/v0.7.0-purple.1) and [v0.7.0-purple.2](https://github.com/24FeiFei1/Larp-Purple/releases/tag/v0.7.0-purple.2) are Windows overlays for larp-more-better 0.7.0-hotfix2. Their release pages contain the original ZIPs, checksums and build information.

1. Copy the clean larp-more-better 0.7.0-hotfix2 base into a separate folder. Keep its libraries and `bin/version.json`.
2. Extract the verified Larp-Purple overlay into that copy and open `larp-launcher.exe`. If the base includes other CPU builds, use `larp-launcher.exe --play --force-v3` to start the standard build.

[larp-more-better releases](https://git.gtahub.st/larp-more-better/larp-more-better/releases) · [Upstream project credits](../CREDITS.md).
