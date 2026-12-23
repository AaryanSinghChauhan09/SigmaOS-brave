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

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

Related SigmaOS **browser** repositories:

- [SigmaOS-chromium](https://github.com/AaryanSinghChauhan09/SigmaOS-chromium) — Chromium browser profile and policy management for SigmaOS
- [SigmaOS-firefox](https://github.com/AaryanSinghChauhan09/SigmaOS-firefox) — Firefox profile and extension manager in Rust
- [SigmaOS-librewolf](https://github.com/AaryanSinghChauhan09/SigmaOS-librewolf) — LibreWolf hardened Firefox profile manager and policy auditor in Rust
- [SigmaOS-waterfox](https://github.com/AaryanSinghChauhan09/SigmaOS-waterfox) — Waterfox hardened profile manager in Rust
- [SigmaOS-zen-browser](https://github.com/AaryanSinghChauhan09/SigmaOS-zen-browser) — Zen Browser workspace, theme, and profile integration in Rust
