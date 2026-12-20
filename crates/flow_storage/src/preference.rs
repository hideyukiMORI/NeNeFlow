use alloc::{format, string::String};
use winsafe::{HKEY, RegistryValue, co};

const KEY: &str = r"Software\NeNeFlow";
const THEME: &str = "Theme";
const GRID: &str = "Grid";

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

fn load(key: &str) -> Result<Option<(String, String)>, PreferenceFailure> {
    let result = HKEY::CURRENT_USER.RegGetValue(
        Some(KEY),
        Some(key),
        co::RRF::RT_REG_SZ | co::RRF::NOEXPAND,
    );
    match result {
        Ok(RegistryValue::Sz(text)) => decode(&text).map(Some),
        Ok(_) => Err(PreferenceFailure::Invalid),
        Err(e) if e == co::ERROR::FILE_NOT_FOUND || e == co::ERROR::PATH_NOT_FOUND => Ok(None),
        Err(_) => Err(PreferenceFailure::Read),
    }
}

fn store(key: &str, name: &str, accent: &str) -> Result<(), PreferenceFailure> {
    if !valid(name) || !valid(accent) {
        return Err(PreferenceFailure::Invalid);
    }
    let value = RegistryValue::Sz(format!("1/{name}/{accent}"));
    HKEY::CURRENT_USER
        .RegSetKeyValue(Some(KEY), Some(key), value)
        .map_err(|_| PreferenceFailure::Write)
}

pub fn load_theme() -> Result<Option<(String, String)>, PreferenceFailure> {
    load(THEME)
}

pub fn store_theme(name: &str, accent: &str) -> Result<(), PreferenceFailure> {
    store(THEME, name, accent)
}

fn grid_values(mode: &str, spacing: &str) -> Result<(bool, u8), PreferenceFailure> {
    let enabled = match mode {
        "on" => true,
        "off" => false,
        _ => return Err(PreferenceFailure::Invalid),
    };
    let step = spacing
        .parse::<u8>()
        .map_err(|_| PreferenceFailure::Invalid)?;
    if format!("{step}") != spacing {
        return Err(PreferenceFailure::Invalid);
    }
    Ok((enabled, step))
}

pub fn load_grid() -> Result<Option<(bool, u8)>, PreferenceFailure> {
    load(GRID)?
        .map(|(mode, spacing)| grid_values(&mode, &spacing))
        .transpose()
}

pub fn store_grid(enabled: bool, spacing: u8) -> Result<(), PreferenceFailure> {
    store(
        GRID,
        if enabled { "on" } else { "off" },
        &format!("{spacing}"),
    )
}

#[test]
fn grid_values_use_a_separate_versioned_pair() {
    assert_ne!(THEME, GRID);
    assert_eq!(grid_values("on", "24"), Ok((true, 24)));
    assert_eq!(grid_values("off", "96"), Ok((false, 96)));
    for (mode, n) in [
        ("yes", "24"),
        ("on", "24x"),
        ("on", "024"),
        ("off", "256"),
        ("on", "-1"),
    ] {
        assert_eq!(grid_values(mode, n), Err(PreferenceFailure::Invalid));
    }
    assert_eq!(decode("2/on/24"), Err(PreferenceFailure::Version));
    assert_eq!(decode("1/on/24/1"), Err(PreferenceFailure::Invalid));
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
