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
