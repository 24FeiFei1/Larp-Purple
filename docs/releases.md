# Downloads, packaging and rollback

[v0.7.0-purple.1](https://github.com/24FeiFei1/Larp-Purple/releases/tag/v0.7.0-purple.1) is an unsigned Windows x64 preview built from [1192e56](https://github.com/24FeiFei1/Larp-Purple/tree/1192e56897c710a19328c14732001f773862d425). It is an overlay for a clean larp-more-better 0.7.0-hotfix2 distribution.

| File | Purpose |
| --- | --- |
| [Windows x64 overlay](https://github.com/24FeiFei1/Larp-Purple/releases/download/v0.7.0-purple.1/Larp-Purple-v0.7.0-purple.1-windows-x64.zip) | Standard x86-64-v3 runtime, desktop launcher, instructions and notices |
| [SHA256SUMS.txt](https://github.com/24FeiFei1/Larp-Purple/releases/download/v0.7.0-purple.1/SHA256SUMS.txt) | Hash of the published ZIP |
| [Corresponding GPL source](https://github.com/24FeiFei1/Larp-Purple/tree/1192e56897c710a19328c14732001f773862d425) | Runtime, launcher, pinned toolchain and build script |

The archive's `BUILD.json` identifies its source commit and build settings. Its internal `SHA256SUMS.txt` lists the packaged file hashes. For source builds, see [BUILDING.md](../BUILDING.md).

## Installation

1. Back up your saves. Copy the base 0.7.0-hotfix2 distribution into a separate directory. Preserve the base libraries and `bin/version.json`.
2. In PowerShell, run `Get-FileHash .\Larp-Purple-v0.7.0-purple.1-windows-x64.zip -Algorithm SHA256`. Compare the result to the published checksum.
3. Extract the overlay into the copied installation and launch `larp-launcher.exe`. For comparison runs, keep settings consistent and set Frame Generation to **Off** explicitly.
4. To roll back, close the preview and run the original installation. Keep preview saves separate until you have verified them and decided which to keep.

Older upstream packages have different libraries, options, and shader caches. Use their own versioned instructions for migration. [Upstream releases](https://git.gtahub.st/larp-more-better/larp-more-better/releases) · [Upstream lineage](../CREDITS.md).
