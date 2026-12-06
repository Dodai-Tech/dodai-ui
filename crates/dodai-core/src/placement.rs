//! Where overlays open and how sheets and search views attach: names shared by every toolkit.

/// Side of the anchor an overlay opens on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopoverPlacement {
    /// Below the trigger.
    #[default]
    Below,
    /// Above the trigger.
    Above,
    /// To the right of the trigger.
    Right,
    /// To the left of the trigger.
    Left,
}

/// Edge a sheet is attached to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SheetEdge {
    /// Slides in from the left.
    Left,
    /// Slides in from the right.
    #[default]
    Right,
}

/// Where a search view opens (Material 3 search view modes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SearchMode {
    /// Results drop down from the search bar in one rounded container.
    #[default]
    Docked,
    /// The view fills its (relatively positioned) parent: back arrow, input, results.
    FullScreen,
}

/// Top app bar size (M3: centre-aligned, small, medium, large).
pub type AppBarSize = crate::AppBarKind;

/// Width of an icon button relative to its height (Material 3: narrow, default, wide).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum IconWidth {
    /// Narrow icon button.
    Narrow,
    /// Default width.
    #[default]
    Default,
    /// Wide icon button.
    Wide,
}

impl IconWidth {
    /// Width as a multiple of the height.
    pub fn factor(self) -> f32 {
        match self {
            Self::Narrow => 0.8,
            Self::Default => 1.0,
            Self::Wide => 1.3,
        }
    }
}

/// Floating action button size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FabSize {
    /// Small.
    Small,
    /// Regular.
    #[default]
    Regular,
    /// Large.
    Large,
}

impl FabSize {
    /// Side length in px relative to the theme control height.
    pub fn side(self, theme: &crate::Theme) -> f32 {
        let h = theme.shape.control_height;
        if theme.look().tonal {
            // M3: 40 / 56 / 96.
            return match self {
                FabSize::Small => 40.0,
                FabSize::Regular => 56.0,
                FabSize::Large => 96.0,
            };
        }
        match self {
            FabSize::Small => h,
            FabSize::Regular => h * 1.2,
            FabSize::Large => h * 1.8,
        }
    }
}

/// Where a slider's value bubble sits relative to the thumb.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BubblePlacement {
    /// Above the thumb.
    Above,
    /// Below the thumb.
    Below,
}

/// How an image fills its frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageFit {
    /// Fill the frame, cropping the overflow.
    #[default]
    Cover,
    /// Whole image visible, letterboxed.
    Contain,
    /// Stretch to the frame.
    Fill,
}

/// Where an item's popup sits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopupPlacement {
    /// On the item itself, at its top centre.
    Over,
    /// Above the item.
    Above,
    /// To the right of the item; flips to its left when the window has no room (default).
    #[default]
    Beside,
}
