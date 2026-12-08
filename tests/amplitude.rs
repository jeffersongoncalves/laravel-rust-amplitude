use laravel_rust_amplitude::{AmplitudeSettings, script};
use serde_json::json;

fn settings() -> AmplitudeSettings {
    AmplitudeSettings {
        api_key: Some("key123".into()),
        ..AmplitudeSettings::default()
    }
}

#[test]
fn builds_the_init_config() {
    let config = settings().to_js_config();
    assert_eq!(config["serverZone"], "US");
    assert_eq!(
        config["cookieOptions"],
        json!({"expiration": 365, "secure": false})
    );
    assert_eq!(config["sessionTimeout"], 1_800_000);
    assert!(!config.contains_key("minIdLength"));

    let mut s = settings();
    s.server_url = Some("https://proxy.example.com".into());
    s.cookie_domain = Some(".example.com".into());
    s.min_id_length = Some(5);
    let config = s.to_js_config();
    assert_eq!(config["serverUrl"], "https://proxy.example.com");
    assert!(!config.contains_key("serverZone"));
    assert_eq!(config["cookieOptions"]["domain"], ".example.com");
    assert_eq!(config["minIdLength"], 5);
}

#[test]
fn renders_sdk_and_init() {
    let mut s = settings();
    let html = script(&s, Some("n"));
    assert!(html.starts_with(
        r#"<script nonce="n" src="https://cdn.amplitude.com/script/key123.js"></script>"#
    ));
    assert!(
        html.contains("LogLevel.None;")
            && html.contains(r#"window.amplitude.init("key123", config);"#)
    );

    s.debug = true;
    s.custom_lib_url = Some("/js/amplitude.js".into());
    let html = script(&s, None);
    assert!(
        html.starts_with(r#"<script src="/js/amplitude.js">"#) && html.contains("LogLevel.Debug;")
    );
    assert_eq!(script(&AmplitudeSettings::default(), None), "");
}
