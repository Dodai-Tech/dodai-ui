//! The size and look of a checkbox or radio.

/// Size and look of a checkbox / radio under a Material (rounded) theme. Other design
/// systems draw their own box and ignore it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckboxVariant {
    /// M3 default: 18 px box inside a 40 px touch target with the state layer.
    #[default]
    Standard,
    /// 18 px box in a 24 px target (dense lists, tables); the state layer shrinks with it.
    Compact,
    /// Bare 18 px box, no state layer and no padding (inline text, tight rows).
    Dense,
    /// 24 px box in a 48 px target (touch-first UIs).
    Large,
    /// Standard size, circular box (selection circles, task lists).
    Round,
    /// Standard size; selected state uses the secondary container instead of `primary`.
    Tonal,
}

impl CheckboxVariant {
    /// Every variant, in display order.
    pub const ALL: [Self; 6] = [
        Self::Standard,
        Self::Compact,
        Self::Dense,
        Self::Large,
        Self::Round,
        Self::Tonal,
    ];
    /// `(touch target, box)` edge lengths in px; a target equal to the box has no state layer.
    pub fn dims(self) -> (f32, f32) {
        match self {
            Self::Standard | Self::Round | Self::Tonal => (40.0, 18.0),
            Self::Compact => (24.0, 18.0),
            Self::Dense => (18.0, 18.0),
            Self::Large => (48.0, 24.0),
        }
    }
    /// Human-readable name.
    pub fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard 40",
            Self::Compact => "Compact 24",
            Self::Dense => "Dense 18",
            Self::Large => "Large 48",
            Self::Round => "Round",
            Self::Tonal => "Tonal",
        }
    }
}
