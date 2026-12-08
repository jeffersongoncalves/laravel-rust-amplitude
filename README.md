![Laravel Rust Amplitude](banners/laravel-rust-amplitude.png)

# Laravel Rust Amplitude

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-amplitude?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-amplitude/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-amplitude/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-amplitude/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-amplitude?style=flat-square)](LICENSE.md)

[Amplitude browser SDK](https://amplitude.com) for [Laravel for Rust](https://laravel.com/rust), with its settings stored in the database: change them without a deploy.

Rust port of [jeffersongoncalves/laravel-amplitude](https://github.com/jeffersongoncalves/laravel-amplitude). The settings live in the same `settings` rows (group `amplitude`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-amplitude = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

```rust
use laravel_rust_amplitude::AmplitudeSettings;

laravel_rust_settings::save(&AmplitudeSettings {
    api_key: Some("abc123".into()),
    server_zone: "EU".into(),
    ..AmplitudeSettings::default()
})
.await?;

// in your layout's <head>; "" without an API key
let amplitude = laravel_rust_amplitude::render().await?;
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, nonce)` renders from given settings.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `api_key` | `None` | API key. Empty renders nothing. |
| `server_zone` | `"US"` | `US` or `EU` (ignored when `server_url` is set). |
| `server_url` | `None` | Custom endpoint (proxy). |
| `custom_lib_url` | `None` | Self-hosted SDK instead of `cdn.amplitude.com/script/<key>.js`. |
| `autocapture` | `true` |  |
| `identity_storage` | `"cookie"` | `cookie`, `localStorage`, `sessionStorage`, `memory`, `none`. |
| `cookie_domain` | `None` |  |
| `cookie_expiration` | `365` | Days. |
| `secure_cookie` | `false` |  |
| `session_timeout_minutes` | `30` |  |
| `min_id_length` | `None` |  |
| `opt_out` | `false` |  |
| `debug` | `false` | `logLevel` Debug instead of None. |
| `flush_queue_size` | `30` |  |
| `flush_interval_millis` | `1000` |  |

Missing rows read as the defaults above (the PHP settings migration's values).

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
