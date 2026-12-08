//! Amplitude browser SDK for Laravel for Rust, configured from the database.
//!
//! [`AmplitudeSettings`] is stored with
//! [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings) in the
//! same `amplitude` group as the PHP package. [`render`] returns the HTML for your layout.

#[allow(unused_imports)]
use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};

/// HTML-escape text for content and quoted attributes.
#[allow(dead_code)]
fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (Laravel's `Js::from` / `@json` with the HEX flags).
#[allow(dead_code)]
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

#[allow(dead_code)]
fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

use serde_json::{Map, Value, json};

/// The `amplitude` settings group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AmplitudeSettings {
    /// API key. Empty = no script.
    pub api_key: Option<String>,
    /// `US` or `EU` (ignored when `server_url` is set).
    pub server_zone: String,
    pub server_url: Option<String>,
    /// Self-hosted browser SDK URL, instead of `cdn.amplitude.com/script/<key>.js`.
    pub custom_lib_url: Option<String>,
    pub autocapture: bool,
    /// `cookie`, `localStorage`, `sessionStorage`, `memory`, `none`.
    pub identity_storage: String,
    pub cookie_domain: Option<String>,
    /// Days.
    pub cookie_expiration: i64,
    pub secure_cookie: bool,
    pub session_timeout_minutes: i64,
    pub min_id_length: Option<i64>,
    pub opt_out: bool,
    /// `logLevel` Debug instead of None.
    pub debug: bool,
    pub flush_queue_size: i64,
    pub flush_interval_millis: i64,
}

impl Default for AmplitudeSettings {
    fn default() -> Self {
        Self {
            api_key: None,
            server_zone: "US".into(),
            server_url: None,
            custom_lib_url: None,
            autocapture: true,
            identity_storage: "cookie".into(),
            cookie_domain: None,
            cookie_expiration: 365,
            secure_cookie: false,
            session_timeout_minutes: 30,
            min_id_length: None,
            opt_out: false,
            debug: false,
            flush_queue_size: 30,
            flush_interval_millis: 1000,
        }
    }
}

impl Settings for AmplitudeSettings {
    const GROUP: &'static str = "amplitude";
}

impl AmplitudeSettings {
    /// The `amplitude.init` options.
    #[must_use]
    pub fn to_js_config(&self) -> Map<String, Value> {
        let mut config = Map::new();
        match self.server_url.as_deref().filter(|url| !url.is_empty()) {
            Some(url) => config.insert("serverUrl".into(), json!(url)),
            None => config.insert("serverZone".into(), json!(self.server_zone)),
        };
        let mut cookie = Map::new();
        if let Some(domain) = self
            .cookie_domain
            .as_deref()
            .filter(|domain| !domain.is_empty())
        {
            cookie.insert("domain".into(), json!(domain));
        }
        cookie.insert("expiration".into(), json!(self.cookie_expiration));
        cookie.insert("secure".into(), json!(self.secure_cookie));
        config.insert("cookieOptions".into(), Value::Object(cookie));
        config.insert("identityStorage".into(), json!(self.identity_storage));
        config.insert("autocapture".into(), json!(self.autocapture));
        config.insert("optOut".into(), json!(self.opt_out));
        config.insert(
            "sessionTimeout".into(),
            json!(self.session_timeout_minutes * 60_000),
        );
        if let Some(length) = self.min_id_length {
            config.insert("minIdLength".into(), json!(length));
        }
        config.insert("flushQueueSize".into(), json!(self.flush_queue_size));
        config.insert(
            "flushIntervalMillis".into(),
            json!(self.flush_interval_millis),
        );
        config
    }
}

/// The Amplitude SDK and `amplitude.init(...)`, or `""` without an API key.
#[must_use]
pub fn script(settings: &AmplitudeSettings, nonce: Option<&str>) -> String {
    let Some(key) = settings.api_key.as_deref().filter(|key| !key.is_empty()) else {
        return String::new();
    };
    let nonce = nonce_attribute(nonce);
    let src = settings
        .custom_lib_url
        .clone()
        .filter(|url| !url.is_empty())
        .unwrap_or_else(|| format!("https://cdn.amplitude.com/script/{key}.js"));
    format!(
        r#"<script{nonce} src="{}"></script>
<script{nonce}>
    (function () {{
        var config = {};
        config.logLevel = window.amplitude.Types.LogLevel.{};
        window.amplitude.init({}, config);
    }})();
</script>"#,
        e(&src),
        js(settings.to_js_config()),
        if settings.debug { "Debug" } else { "None" },
        js(key)
    )
}

/// [`script`] with the stored settings and the request's CSP nonce
/// (`laravel::view::csp_nonce`, set by e.g. laravel-rust-security-headers).
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render() -> laravel::Result<String> {
    let settings = laravel_rust_settings::get::<AmplitudeSettings>().await?;
    Ok(script(&settings, laravel::view::csp_nonce().as_deref()))
}
