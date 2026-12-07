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

/// How far a tooltip sits from the pointer, right and down.
pub const TOOLTIP_OFFSET: [f32; 2] = [14.0, 18.0];

/// The top-left corner for a tooltip `size` big, pointer at `cursor`, in a window `window` big
/// (all in logical pixels): beside the pointer by [`TOOLTIP_OFFSET`], flipped to the pointer's
/// left or top where it would leave the window, and finally kept inside it (pinned to the
/// top-left corner when the window is smaller than the tooltip).
#[must_use]
pub fn tooltip_origin(cursor: [f32; 2], size: [f32; 2], window: [f32; 2]) -> [f32; 2] {
    let mut at = [cursor[0] + TOOLTIP_OFFSET[0], cursor[1] + TOOLTIP_OFFSET[1]];
    for i in 0..2 {
        if at[i] + size[i] > window[i] {
            at[i] = cursor[i] - TOOLTIP_OFFSET[i] - size[i];
        }
        at[i] = at[i].min(window[i] - size[i]).max(0.0);
    }
    at
}

#[cfg(test)]
mod tooltip_tests {
    use super::*;

    const WINDOW: [f32; 2] = [800.0, 600.0];
    const SIZE: [f32; 2] = [120.0, 30.0];

    #[test]
    fn with_room_it_sits_beside_the_pointer() {
        assert_eq!(tooltip_origin([100.0, 100.0], SIZE, WINDOW), [114.0, 118.0]);
    }

    #[test]
    fn it_flips_to_the_other_side_at_the_right_and_bottom_edges() {
        let at = tooltip_origin([790.0, 100.0], SIZE, WINDOW);
        assert!(at[0] + SIZE[0] <= 790.0, "left of the pointer: {at:?}");
        assert_eq!(at[1], 118.0, "still below it");
        let at = tooltip_origin([100.0, 590.0], SIZE, WINDOW);
        assert!(at[1] + SIZE[1] <= 590.0, "above the pointer: {at:?}");
        assert_eq!(at[0], 114.0, "still right of it");
    }

    #[test]
    fn it_never_leaves_the_window_wherever_the_pointer_is() {
        for x in [0.0, 1.0, 400.0, 799.0, 800.0] {
            for y in [0.0, 1.0, 300.0, 599.0, 600.0] {
                let at = tooltip_origin([x, y], SIZE, WINDOW);
                assert!(at[0] >= 0.0 && at[1] >= 0.0, "{x},{y}: {at:?}");
                assert!(at[0] + SIZE[0] <= WINDOW[0], "{x},{y}: {at:?}");
                assert!(at[1] + SIZE[1] <= WINDOW[1], "{x},{y}: {at:?}");
            }
        }
    }

    #[test]
    fn a_window_smaller_than_the_tooltip_pins_it_to_the_corner() {
        assert_eq!(tooltip_origin([5.0, 5.0], SIZE, [50.0, 20.0]), [0.0, 0.0]);
    }
}
