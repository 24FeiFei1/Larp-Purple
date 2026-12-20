# Changelog

## v0.7.0-purple.1

Source commit `1192e56`. Preview for the Windows 0.7.0-hotfix2 distribution. [Release notes and downloads](https://github.com/24FeiFei1/Larp-Purple/releases/tag/v0.7.0-purple.1).

- Fixed initial activation and re-entry for aliased UAV textures.
- Checked actual GPU completion before reusing resources, including stale wakeups, failed fence event registration and device removal.
- Corrected unaligned guest barrier reads and paging event ownership.
- Updated NVIDIA heap recovery to distinguish a known driver default from an unknown value and to verify the requested result.
- Reduced temporary copies in pipeline storage and moved pending record copying outside the writer lock.
- Retained the existing graphics profiles and native Windows PSO cache scoping.

See [CREDITS.md](CREDITS.md) for earlier upstream changes and attribution.
