use alloc::{format, string::String};
use winsafe::{HKEY, RegistryValue, co};

const KEY: &str = r"Software\NeNeFlow";
const VALUE: &str = "Theme";

#[derive(Debug, PartialEq, Eq)]
pub enum PreferenceFailure {
    Read,
    Version,
    Invalid,
    Write,
}

fn decode(s: &str) -> Result<(String, String), PreferenceFailure> {
    let (version, names) = s.split_once('/').ok_or(PreferenceFailure::Invalid)?;
    if version != "1" {
        return Err(PreferenceFailure::Version);
    }
    let (name, accent) = names.split_once('/').ok_or(PreferenceFailure::Invalid)?;
    if !valid(name) || !valid(accent) {
        return Err(PreferenceFailure::Invalid);
    }
    Ok((name.into(), accent.into()))
}

fn valid(name: &str) -> bool {
    (1..=48).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

pub fn load_theme() -> Result<Option<(String, String)>, PreferenceFailure> {
    let result = HKEY::CURRENT_USER.RegGetValue(
        Some(KEY),
        Some(VALUE),
        co::RRF::RT_REG_SZ | co::RRF::NOEXPAND,
    );
    match result {
        Ok(RegistryValue::Sz(text)) => decode(&text).map(Some),
        Ok(_) => Err(PreferenceFailure::Invalid),
        Err(e) if e == co::ERROR::FILE_NOT_FOUND || e == co::ERROR::PATH_NOT_FOUND => Ok(None),
        Err(_) => Err(PreferenceFailure::Read),
    }
}

pub fn store_theme(name: &str, accent: &str) -> Result<(), PreferenceFailure> {
    if !valid(name) || !valid(accent) {
        return Err(PreferenceFailure::Invalid);
    }
    let value = RegistryValue::Sz(format!("1/{name}/{accent}"));
    HKEY::CURRENT_USER
        .RegSetKeyValue(Some(KEY), Some(VALUE), value)
        .map_err(|_| PreferenceFailure::Write)
}

#[test]
fn settings_are_versioned_and_unambiguous() {
    assert_eq!(
        decode("1/tokyo-night/auto"),
        Ok(("tokyo-night".into(), "auto".into()))
    );
    assert_eq!(decode("2/nord/Iris"), Err(PreferenceFailure::Version));
    for invalid in ["", "1//auto", "1/x/", "1/nord/auto/extra", "1/nord/auto\0"] {
        assert_eq!(decode(invalid), Err(PreferenceFailure::Invalid));
    }
}
