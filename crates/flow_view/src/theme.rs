mod base;
use alloc::{format, string::String};
use base::BASES;

pub(crate) const COUNT: usize = BASES.len();
const ACCENTS: [&str; 6] = ["auto", "Azure", "Iris", "Rose", "Cyan", "Lime"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Theme {
    base: usize,
    accent: usize,
}

impl Theme {
    pub const NAVY: Self = Self { base: 0, accent: 0 };

    pub fn from_names(name: &str, accent: &str) -> Option<Self> {
        Some(Self {
            base: BASES.iter().position(|b| b.name == name)?,
            accent: ACCENTS.iter().position(|a| *a == accent)?,
        })
    }

    pub fn names(self) -> (&'static str, &'static str) {
        (BASES[self.base].name, ACCENTS[self.accent])
    }

    pub(super) fn index(self) -> usize {
        self.base
    }
    pub(super) fn with_base(self, base: usize) -> Self {
        Self { base, ..self }
    }
    pub(super) fn with_accent(self, accent: usize) -> Self {
        Self { accent, ..self }
    }
    pub(super) fn base_name(self) -> &'static str {
        self.names().0
    }
    pub(super) fn accent_name(self) -> &'static str {
        if self.accent == 0 {
            "標準"
        } else {
            self.names().1
        }
    }
    pub(super) fn title(self) -> String {
        format!("{}  /  {}", self.base_name(), self.accent_name())
    }

    pub(super) fn paper(self) -> u32 {
        BASES[self.base].paper
    }
    fn surface(self, navy: u32, percent: u32) -> u32 {
        if self.base == 0 {
            navy
        } else {
            blend(self.paper(), BASES[self.base].text, percent)
        }
    }
    pub(super) fn panel(self) -> u32 {
        self.surface(0x11223b, 6)
    }
    pub(super) fn band(self) -> u32 {
        self.surface(0x0e1b31, 3)
    }
    pub(super) fn focus(self) -> u32 {
        self.surface(0x16385e, 14)
    }
    fn tone(self, dark: u32, light: u32) -> u32 {
        if luminance(self.paper()) > 0.18 {
            light
        } else {
            dark
        }
    }

    // focus は本文色側へ最も寄せた面。色相を保つため不足するときだけ明暗を動かす。
    fn readable(self, color: u32) -> u32 {
        let limit = self.tone(0xffffff, 0);
        let background = luminance(self.focus());
        for step in 0..20 {
            let candidate = blend(color, limit, step * 5);
            if ratio(luminance(candidate), background) >= 4.5 {
                return candidate;
            }
        }
        limit
    }

    pub(super) fn ink(self) -> u32 {
        self.readable(BASES[self.base].text)
    }
    pub(super) fn muted(self) -> u32 {
        if self.base == 0 {
            0xbbcce0
        } else {
            self.readable(blend(self.paper(), self.ink(), 73))
        }
    }
    pub(super) fn old(self) -> u32 {
        self.readable(self.tone(0xffb579, 0x903600))
    }
    pub(super) fn new_side(self) -> u32 {
        self.readable(self.tone(0x68e6bb, 0x006047))
    }
    pub(super) fn control(self) -> u32 {
        let standard = BASES[self.base].accent;
        let dark = [standard, 0x65bdff, 0xbaa7ff, 0xff9ac8, 0x6cdeff, 0xe3ea73];
        let light = [standard, 0x004da7, 0x5836a5, 0x922364, 0x005b76, 0x515c00];
        self.readable(self.tone(dark[self.accent], light[self.accent]))
    }
}

fn blend(a: u32, b: u32, p: u32) -> u32 {
    let channel = |shift: u32| {
        ((((a >> shift) & 255) * (100 - p) + ((b >> shift) & 255) * p + 50) / 100) << shift
    };
    channel(16) | channel(8) | channel(0)
}

fn ratio(a: f64, b: f64) -> f64 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn luminance(color: u32) -> f64 {
    let [_, r, g, b] = color.to_be_bytes();
    let linear = |channel: u8| {
        let v = f64::from(channel) / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

pub(super) fn rgb(color: u32) -> (f32, f32, f32, f32) {
    let [_, r, g, b] = color.to_be_bytes();
    (
        f32::from(r) / 255.,
        f32::from(g) / 255.,
        f32::from(b) / 255.,
        1.,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn themes_are_distinct_and_readable() {
        let mut seen = alloc::collections::BTreeSet::new();
        for base in 0..COUNT {
            for accent in 0..ACCENTS.len() {
                let t = Theme { base, accent };
                let (name, key) = t.names();
                assert!(seen.insert((name, key)));
                assert_eq!(Theme::from_names(name, key), Some(t));
                for surface in [t.paper(), t.panel(), t.band(), t.focus()] {
                    for text in [t.ink(), t.muted(), t.old(), t.new_side(), t.control()] {
                        assert!(
                            ratio(luminance(surface), luminance(text)) >= 4.5,
                            "{name} {surface:x} {text:x}"
                        );
                    }
                }
            }
        }
        assert_eq!(seen.len(), 756);
    }

    #[test]
    fn navy_defaults_to_azure_and_unknown_names_are_rejected() {
        assert_eq!(Theme::NAVY.control(), 0x65bdff);
        assert_eq!(
            Theme::from_names("Navy", "Azure").map(Theme::control),
            Some(0x65bdff)
        );
        assert!(Theme::from_names("invalid", "auto").is_none());
        assert!(Theme::from_names("nord", "invalid").is_none());
    }
}
