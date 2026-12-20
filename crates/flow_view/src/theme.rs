mod base;
use alloc::{format, string::String};
use base::BASES;

const ACCENTS: [&str; 5] = ["Azure", "Iris", "Rose", "Cyan", "Lime"];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Theme {
    base: usize,
    accent: usize,
}

impl Theme {
    pub(super) fn selected_base(self) -> crate::action::Action {
        crate::action::Action::Base(self.base)
    }
    pub(super) const NAVY: Self = Self { base: 0, accent: 0 };

    pub(super) fn with_base(self, base: usize) -> Self {
        Self { base, ..self }
    }
    pub(super) fn with_accent(self, accent: usize) -> Self {
        Self { accent, ..self }
    }
    pub(super) fn base_name(self) -> &'static str {
        BASES[self.base].name
    }
    pub(super) fn accent_name(self) -> &'static str {
        ACCENTS[self.accent]
    }
    pub(super) fn title(self) -> String {
        format!(
            "{} / {}    {:03} / 125",
            self.base_name(),
            self.accent_name(),
            self.base * ACCENTS.len() + self.accent + 1
        )
    }

    pub(super) fn paper(self) -> u32 {
        BASES[self.base].paper
    }
    pub(super) fn panel(self) -> u32 {
        BASES[self.base].panel
    }
    pub(super) fn band(self) -> u32 {
        BASES[self.base].band
    }
    pub(super) fn focus(self) -> u32 {
        BASES[self.base].focus
    }
    fn tone(self, dark: u32, light: u32) -> u32 {
        if BASES[self.base].light { light } else { dark }
    }
    pub(super) fn ink(self) -> u32 {
        self.tone(0xeff6ff, 0x112339)
    }
    pub(super) fn muted(self) -> u32 {
        self.tone(0xbbcce0, 0x374658)
    }
    pub(super) fn old(self) -> u32 {
        self.tone(0xffb579, 0x903600)
    }
    pub(super) fn new_side(self) -> u32 {
        self.tone(0x68e6bb, 0x006047)
    }
    pub(super) fn control(self) -> u32 {
        let dark = [0x65bdff, 0xbaa7ff, 0xff9ac8, 0x6cdeff, 0xe3ea73];
        let light = [0x004da7, 0x5836a5, 0x922364, 0x005b76, 0x515c00];
        self.tone(dark[self.accent], light[self.accent])
    }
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

    #[test]
    fn themes_are_distinct_and_readable() {
        let mut seen = alloc::collections::BTreeSet::new();
        for base in 0..BASES.len() {
            for accent in 0..ACCENTS.len() {
                let t = Theme { base, accent };
                assert!(seen.insert((t.paper(), t.control())));
                for surface in [t.paper(), t.panel(), t.band(), t.focus()] {
                    for text in [t.ink(), t.muted(), t.old(), t.new_side(), t.control()] {
                        let a = luminance(surface) + 0.05;
                        let b = luminance(text) + 0.05;
                        assert!(a.max(b) / a.min(b) >= 4.5, "{t:?} {surface:x} {text:x}");
                    }
                }
            }
        }
        assert_eq!(seen.len(), 125);
    }
}
