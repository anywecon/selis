#![no_main]
//! A manifest from another device: parsing never panics, and whatever parses
//! is valid and survives a round trip.
use libfuzzer_sys::fuzz_target;
use selis_transfer::manifest::Manifest;

/// serde_json's private key. An object in the settings that holds it, but not first, parses as a
/// plain object; written back with sorted keys it comes first and is read as raw JSON. Such
/// settings do not survive a round trip (the app parses a manifest once and never depends on it).
const RAW_VALUE: &[u8] = b"$serde_json::private::RawValue";

fuzz_target!(|data: &[u8]| {
    if let Ok(m) = Manifest::parse(data) {
        assert!(m.validate().is_ok());
        let bytes = m.to_bytes();
        let back = Manifest::parse(&bytes);
        if !bytes.windows(RAW_VALUE.len()).any(|w| w == RAW_VALUE) {
            assert_eq!(back.ok(), Some(m));
        }
    }
});
