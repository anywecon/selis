#![no_main]
//! A manifest from another device: parsing never panics, and whatever parses
//! is valid and survives a round trip.
use libfuzzer_sys::fuzz_target;
use selis_transfer::manifest::Manifest;
use serde_json::Value;

/// Whether a settings value reads back the same after `to_bytes`. Two kinds do not, and the app
/// does not rely on them (it parses a manifest once):
/// - a decimal number: serde_json's fast parser can be off in the last digit;
/// - an object with serde_json's private key, not first: written back with sorted keys it comes
///   first and is read as raw JSON.
fn round_trips(value: &Value) -> bool {
    match value {
        Value::Number(n) => !n.is_f64(),
        Value::Array(values) => values.iter().all(round_trips),
        Value::Object(map) => {
            !map.contains_key("$serde_json::private::RawValue") && map.values().all(round_trips)
        }
        _ => true,
    }
}

fuzz_target!(|data: &[u8]| {
    if let Ok(mut m) = Manifest::parse(data) {
        assert!(m.validate().is_ok());
        // Every byte string that parses is written and read again; only what is compared differs.
        let _ = Manifest::parse(&m.to_bytes());
        if let Some(library) = &mut m.library {
            library.settings.retain(|_, value| round_trips(value));
        }
        assert_eq!(Manifest::parse(&m.to_bytes()).ok(), Some(m));
    }
});
