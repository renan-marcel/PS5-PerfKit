# Third-Party Notices

PS5-PerfKit is an independent performance analysis and instrumentation toolkit.
It preserves all third-party licenses and does not copy GPL code into permissive
(`MIT OR Apache-2.0`) crates.

## Ecosystem Repositories Referenced (Not Vendored)

| Project | Repository | License | Usage in PS5-PerfKit |
|---|---|---|---|
| PS5_PayloadSDK | https://github.com/renan-marcel/PS5_PayloadSDK (fork of mihawk-99/PS5_PayloadSDK & ps5-payload-dev/sdk) | GPL-3.0-or-later | External platform SDK boundary; isolated behind GPL adapter crates |
| PS5_Vulkan | https://github.com/renan-marcel/PS5_Vulkan (fork of mihawk-99/PS5_Vulkan) | GPL-3.0-or-later (RADV/Mesa: MIT; ash: MIT/Apache-2.0) | External Vulkan wrapper/driver boundary; isolated behind GPL adapter crates |
| PS5_VulkanTemplate | https://github.com/renan-marcel/PS5_VulkanTemplate (fork of mihawk-99/PS5_VulkanTemplate & SaschaWillems/Vulkan) | MIT (root/C++) / GPL-3.0-or-later (`rust/`) | External consumer; `ps5vk-benchmark-2` JSON/CSV data format read via clean-room importer |

## Direct Third-Party Dependencies

### Rust Workspace (Permissive Crates)

Recorded and audited via `tools/check_licenses.py` against `Cargo.toml` and `Cargo.lock`:
- `serde`, `serde_json` — MIT OR Apache-2.0
- `sha2` — MIT OR Apache-2.0
- `csv` — Unlicense OR MIT

### .NET 10 Desktop (`desktop/PerfKit.Studio`)

- `Avalonia`, `Avalonia.Desktop`, `Avalonia.Themes.Fluent` — MIT
- `xunit`, `Microsoft.NET.Test.Sdk`, `xunit.runner.visualstudio` — Apache-2.0 / MIT

## Trademark & Independence Notice

PlayStation and PS5 are trademarks of Sony Interactive Entertainment Inc.
PS5-PerfKit is an independent homebrew tooling project with no affiliation with
or endorsement from Sony Interactive Entertainment Inc. No Sony proprietary SDK
files, firmware data, or copyrighted game assets are included.
