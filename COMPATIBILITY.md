# Compatibility

## Windows requirements

- Windows x64 with an x86-64-v3-capable CPU and OS support for its instruction set.
- A Direct3D 12 GPU and driver supporting the features exercised by the title. Mesh shaders, Shader Model 6.6 and DXR are needed for the tested rendering path.
- A locally available game directory you are entitled to use. The standalone package opens from a fresh folder. Older preview overlays require the matching base installation listed in [the setup guide](docs/releases.md).
- Sufficient available GPU memory, system commit and disk space for the title and shader cache. Required capacity varies with scene, cache state and settings.

## Coverage

![Validation coverage](docs/assets/hardware-support.svg)

The v0.7.0-purple.1 preview was tested on Windows 11 with Ryzen 5 5600G, GeForce RTX 4060 8 GB, driver 621.47 and 16 GB of RAM. Evidence includes unit tests, five physical D3D12 checks and a separate capture of the opening cinematic. See [benchmarks](BENCHMARKS.md) and the [release notes](https://github.com/24FeiFei1/Larp-Purple/releases/tag/v0.7.0-purple.1) for test conditions.

AMD, Intel, other NVIDIA generations, and Wine or Proton still need physical validation for this preview. Zen 3 builds are experimental. The public overlay uses the standard x86-64-v3 runtime.

## Known limitations

- Device loss during extended play is under investigation. The release test host reported D3D12 Debug Layer IDs 1223 and 645 during startup probes before fallback.
- Shader and pipeline warm-up can lengthen the first launch. Check the log for progress, cache path, and GPU and system memory pressure if startup stalls.
- Upstream presets can enable Frame Generation. Turn it off explicitly when measuring rendered FPS.
- The public preview is unsigned. Check the published checksum and build from the corresponding source if you prefer.

For crashes, capture the error code and review the local archive from `bin\larp.exe zip-logs` before sharing. For `0x887A0005` or `0x887A0006`, reproduce in a separate diagnostic run with `LARP_D3D12_DRED=1`. See [reporting guidance](CONTRIBUTING.md) and [historical troubleshooting notes](docs/troubleshooting-and-crashes.md).
