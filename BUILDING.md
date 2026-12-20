# Build and test

Use Windows x64, Rustup, Visual C++ Build Tools with the Desktop development with C++ workload, and the Windows SDK. Open a Developer PowerShell if the compiler or SDK tools are absent from your normal shell. Rustup selects the toolchain and MSVC target from [rust-toolchain.toml](rust-toolchain.toml).

From the root of the checkout:

```powershell
rustc --version --verbose
.\tools\build-purple.ps1
```

The script builds the runtime at the root and builds the launcher from its separate Cargo workspace. It stages the x86-64-v3 runtime, launcher, and project notices in `target/purple` and prints SHA-256 hashes for the executables. This staging directory is a Windows overlay. Use a separate copy of the base distribution to run it. See [release packaging](docs/releases.md).

To build the experimental Zen 3 variant alongside x86-64-v3, pass `-WithZen3`. The script writes both variants to `target/purple-zen3`. Results from that variant belong in a separate test series. The public v0.7.0-purple.1 ZIP contains the standard variant.

## Package an existing build

Use PowerShell 7 and an output path that does not exist. Prepare a reviewed
notices directory with the Cargo dependency inventory, dependency license
texts, and upstream notices. Supply the exact source commit and compiler
version used for the input executables.

```powershell
.\tools\package-purple.ps1 -RuntimePath .\target\purple\bin\larp.exe `
  -LauncherPath .\target\purple\larp-launcher.exe -NoticesDirectory .\reviewed-notices `
  -OutputDirectory .\target\purple-package -Version v0.7.0-purple.1 `
  -SourceCommit 1192e56897c710a19328c14732001f773862d425 -RustVersion 1.98.1
```

Use the example version and commit only when packaging those exact inputs.
The script writes a ZIP and its external checksum. The ZIP includes build
metadata, installation instructions, notices, and checksums for all other
entries. Verify that the release links to the corresponding source before
publishing.

## Tests

Run from the repository root. The frame report requires Python 3.9 or newer.

```powershell
cargo test --workspace
cargo check --workspace --features diagnostics
cargo clippy --locked --lib -p larp-pipeline
cargo test --locked -p larp-gpu --lib --features diagnostics -- deferred_ the_deferred legacy_windows_blobs_are_ignored_and_incomplete_identity_reuses_only_memory wake_requires_real_completion_before_reuse diagnostic_views_are_lazy_and_reset_between_lists
python -B -m unittest discover -s tools/frame-report
Push-Location launcher
try {
    cargo test --locked -p larp-settings -p larp-launcher --lib
} finally {
    Pop-Location
}
```

The [Stability workflow](.github/workflows/stability.yml) runs a focused set of Windows regressions. It can also build a verification overlay on manual dispatch. Run D3D12 hardware checks on a physical test host and record their results separately. See [benchmark and gameplay protocols](BENCHMARKS.md).
