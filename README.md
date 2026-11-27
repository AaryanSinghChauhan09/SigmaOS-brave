# SigmaOS-brave

Brave browser integration and launcher profile manager in Rust for SigmaOS.

## Features

- Multi-profile management with duplicate and empty-name validation
- Privacy policy enforcement (Shields, fingerprinting protection, HTTPS-only, DoH)
- Launch argument builder (`--user-data-dir`, `--profile-directory`, `--incognito`, `--tor`)
- Chromium-compatible JSON policy rendering

## Usage

```bash
cargo run -- args Default
cargo test
```

## License

GPL-3.0-or-later

## See Also

Related SigmaOS **browser** repositories:

- [SigmaOS-chromium](../SigmaOS-chromium/README.md) — Chromium browser profile and policy management for SigmaOS
- [SigmaOS-firefox](../SigmaOS-firefox/README.md) — Firefox profile and extension manager in Rust
- [SigmaOS-librewolf](../SigmaOS-librewolf/README.md) — LibreWolf hardened Firefox profile manager and policy auditor in Rust
- [SigmaOS-waterfox](../SigmaOS-waterfox/README.md) — Waterfox hardened profile manager in Rust
- [SigmaOS-zen-browser](../SigmaOS-zen-browser/README.md) — Zen Browser workspace, theme, and profile integration in Rust
