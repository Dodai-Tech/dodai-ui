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
