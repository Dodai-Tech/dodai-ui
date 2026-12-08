//! Widget components and spawn helpers (`impl Bundle` functions).
//!
//! Spawn with `commands.spawn(button("Go", ButtonVariant::Primary))` or nest
//! with `children![...]`. Colours, sizes and shapes are filled in each frame by
//! the plugin's styling systems from the active theme, so the same entity
//! re-skins when the theme switches.

use bevy::prelude::*;
use bevy::ui::{FocusPolicy, RelativeCursorPosition};

/// What the pointer is doing to a control. Kept up to date by [`crate::DodaiUiPlugin`]
/// from picking events; every widget requires it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlPointer {
    /// Not over the control.
    #[default]
    None,
    /// Over the control.
    Hovered,
    /// Held down on the control.
    Pressed,
}
use dodai_core::{ButtonVariant, Color as Rgba, Tone};

use crate::surface::{Surface, SurfaceCrop};

/// Colour a widget's text children inherit (written by the style systems).
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Foreground(pub Rgba);

impl Default for Foreground {
    fn default() -> Self {
        Self(Rgba::hex(0xffffff))
    }
}

/// A font family of the theme's typography (for [`TextRole::Styled`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// `typography.display`.
    Display,
    /// `typography.body`.
    Body,
    /// `typography.mono`.
    Mono,
}

/// A palette text colour (for [`TextRole::Styled`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    /// `palette.text`.
    Text,
    /// `palette.text_muted`.
    Muted,
    /// `palette.text_disabled`.
    Disabled,
    /// `palette.primary`.
    Primary,
    /// `palette.link`.
    Link,
    /// The panel title colour.
    Title,
    /// A status colour (`palette.success` …).
    Tone(Tone),
}

/// Typographic role of a [`UiText`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TextRole {
    /// Large display heading (`size_xl`), uppercase per `uppercase_labels`.
    Heading,
    /// Sub-heading (`size_lg`), uppercase per `uppercase_labels`.
    Subheading,
    /// Body text (`size_md`).
    Body,
    /// Small label (`size_sm`), uppercase per `uppercase_labels`.
    Label,
    /// Muted secondary text (`size_sm`).
    Muted,
    /// Monospace-styled text (`size_sm`; the bundled font is used).
    Mono,
    /// Smallest muted text (`size_xs`).
    Caption,
    /// Control label (`size_sm`), colour inherited, uppercase per tokens.
    Control,
    /// Small control label (`size_xs`), colour inherited, uppercase per tokens.
    ControlSmall,
    /// Raw content (`size_md`), colour inherited, never re-cased.
    Content,
    /// A role of the Material type scale (size from the theme's scale; colour inherited).
    Type(dodai_core::TypeRole),
    /// An explicit size, family and palette colour; uppercased with the theme's labels when
    /// `upper`.
    Styled {
        /// Size px.
        size: f32,
        /// Family.
        family: Family,
        /// Colour.
        ink: Ink,
        /// Label casing.
        upper: bool,
    },
}

/// Marks a button's label so its size follows the button's [`dodai_core::ControlSize`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ButtonLabel(pub dodai_core::ControlSize);

/// Themed text: `raw` is stored un-cased; the system derives the displayed
/// string, size and colour from tokens (so theme changes re-case it).
#[derive(Component, Debug, Clone, PartialEq)]
pub struct UiText {
    /// Source string.
    pub raw: String,
    /// Role.
    pub role: TextRole,
}

/// Themed button.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(ControlPointer, FocusPolicy::Block, Surface, Foreground, SurfaceCrop)]
pub struct UiButton {
    /// Emphasis.
    pub variant: ButtonVariant,
    /// Ignore input and show the disabled style.
    pub disabled: bool,
    /// Size step (height, padding and label size).
    pub size: dodai_core::ControlSize,
    /// Square corners instead of the design's own button shape.
    pub square: bool,
    /// No label: the button is as wide as it is high.
    pub icon_only: bool,
    /// Which end is cropped, drawn the way the design crops buttons (`None` = uncropped).
    pub crop: Option<dodai_core::Crop>,
}

/// The double tick a cut-corner crop draws on the far end of a button.
#[derive(Component)]
pub(crate) struct CropTick;
/// One bar of a [`CropTick`].
#[derive(Component)]
pub(crate) struct CropBar;

/// Panel / card.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
#[require(Surface, Foreground)]
pub struct UiPanel {
    /// Highlight the border (and title).
    pub focused: bool,
}

/// Tag / badge.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Surface, Foreground)]
pub struct UiTag {
    /// Status tone.
    pub tone: Tone,
    /// Solid fill vs outlined.
    pub solid: bool,
}

/// Row of tabs.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UiTabs;

/// One tab.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
#[require(Surface, ControlPointer, Foreground)]
pub struct UiTab {
    /// Active tab.
    pub active: bool,
}

/// The close cross inside a tab (see [`tab_closable`]). Pressing it sends
/// [`ControlKind::Close`] for the tab and does not select it.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[require(ControlPointer)]
pub struct TabClose;

/// Marks the "+" tab of [`tabs_editable`]: pressing it sends [`ControlKind::Add`] and
/// never becomes the active tab. Put it on a [`UiTab`].
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TabAdd;

/// Which toggle control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToggleKind {
    /// Track + thumb switch.
    Switch,
    /// Box with a mark.
    Checkbox,
    /// Round (in rounded themes) single-choice mark; exclusive among siblings.
    Radio,
}

/// Switch / checkbox / radio.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Surface, ControlPointer)]
pub struct UiToggle {
    /// Control kind.
    pub kind: ToggleKind,
    /// Checked.
    pub on: bool,
    /// Ignore input.
    pub disabled: bool,
}

/// Progress bar (`value` in `0..=1`).
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Surface)]
pub struct UiProgress {
    /// Fraction `0..=1`.
    pub value: f32,
    /// Status tone (`None` = brand colour).
    pub tone: Option<Tone>,
    /// Thickness of the Material 3 bar.
    pub weight: dodai_core::busy::m3::Weight,
}

/// Draggable slider.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
#[require(Surface, ControlPointer, RelativeCursorPosition)]
pub struct UiSlider {
    /// Current value.
    pub value: f32,
    /// Minimum.
    pub min: f32,
    /// Maximum.
    pub max: f32,
    /// Runs bottom to top instead of left to right.
    pub vertical: bool,
    /// The low thumb of a range slider (`value` is then the high one).
    pub lo: Option<f32>,
}

impl UiSlider {
    /// The low thumb's fraction of the range (`0` for a plain slider).
    pub fn lo_fraction(&self) -> f32 {
        match self.lo {
            Some(lo) if self.max > self.min => {
                ((lo - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
            }
            _ => 0.0,
        }
    }

    /// The value under a pointer at `n` (`-0.5..=0.5` from the centre of the slider, y down).
    pub fn value_at(&self, n: Vec2) -> f32 {
        let f = if self.vertical { 0.5 - n.y } else { n.x + 0.5 };
        self.min + f.clamp(0.0, 1.0) * (self.max - self.min)
    }

    /// Value as a fraction of the range, `0..=1`.
    pub fn fraction(&self) -> f32 {
        if self.max > self.min {
            ((self.value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

/// How a text field looks: the Material filled field, a bare field for embedding, a drawn focus
/// ring.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UiFieldLook {
    /// A tonal container with no outline.
    pub filled: bool,
    /// No container at all (no fill, border, glow or height).
    pub bare: bool,
    /// Draw the focus ring even without focus.
    pub focused: bool,
}

/// Single-line text input (keyboard focus via click).
#[derive(Component, Debug, Clone, PartialEq, Default)]
#[require(Surface, ControlPointer)]
pub struct UiTextInput {
    /// Current text.
    pub value: String,
    /// Shown while empty.
    pub placeholder: String,
    /// Show bullets instead of the characters.
    pub masked: bool,
    /// Visible lines (`1` = single line).
    pub lines: u8,
}

/// Selectable list row.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
#[require(Surface, ControlPointer, Foreground)]
pub struct UiListItem {
    /// Selected row.
    pub selected: bool,
}

/// 1-px separator.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UiDivider {
    /// Vertical instead of horizontal.
    pub vertical: bool,
}

/// Tooltip text shown near the cursor while this entity is hovered.
#[derive(Component, Debug, Clone, PartialEq)]
#[require(ControlPointer)]
pub struct UiTooltip(pub String);

/// A tab drawn in the secondary style: the active one underlined in the primary colour, no
/// fill. Put it on a [`UiTab`].
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct TabSecondary;

/// A tab that cannot be picked: greyed. Put it on a [`UiTab`] (and give it no action).
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct TabDisabled;

/// The look options of a switch, checkbox or radio (the builders' `variant`, `icons`, `animation`).
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct UiToggleLook {
    /// Size and shape of a checkbox or radio under a rounded design.
    pub variant: dodai_core::CheckboxVariant,
    /// A tick or cross inside the switch thumb.
    pub icons: bool,
    /// How the switch thumb travels; the design's own when `None`.
    pub animation: Option<dodai_core::motion::SelectionMotion>,
    /// Half-checked: drawn as a dash.
    pub mixed: bool,
}

/// The tick or cross inside a switch thumb.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct ToggleMark;

/// Where a switch thumb is on its way to and where it is now, as px from the track's left edge.
#[derive(Component, Debug, Clone, Copy, PartialEq, Default)]
pub struct ThumbGlide {
    pub(crate) to: f32,
    pub(crate) at: f32,
    pub(crate) started: bool,
}

/// A raised button: the design's elevated tokens (the `Secondary` look where it does not lift).
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct UiElevated;

/// Marks a button drawn without its border, whatever the design gives its variant (a calendar's
/// day cell).
#[derive(Component, Default, Clone, Copy)]
pub struct UiFlat;

/// The gap in px between the two bars of a cropped button's tick.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiCutGap(pub f32);

/// Fills a panel or card with the accent colour and its text with the on-accent colour.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct UiAccent;

/// Draws an unchecked checkbox half-way: on, with a dash instead of the mark (a group with
/// some members picked).
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct ToggleMixed;

/// Fills a [`UiSlider`] from the middle of its track to the thumb (a balance).
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct SliderCentred;

/// A tick mark at this fraction of a slider's track; a child of the slider ([`slider_tick`]).
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct SliderTick(pub f32);

/// A value pill following a slider's thumb, over (`true`) or under it; a child of the slider
/// ([`slider_bubble`]).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SliderBubble(pub bool);

/// A tick mark for a slider, at fraction `f` of its track: spawn it as the slider's child.
pub fn slider_tick(f: f32) -> impl Bundle {
    (
        SliderTick(f.clamp(0.0, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
        Surface::default(),
        Pickable::IGNORE,
    )
}

/// A pill with `label` that follows a slider's thumb, over (`above`) or under it: spawn it as
/// the slider's child (and leave room for it around the slider).
pub fn slider_bubble(label: impl Into<String>, above: bool) -> impl Bundle {
    (
        SliderBubble(above),
        Node {
            position_type: PositionType::Absolute,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        Surface::default(),
        Pickable::IGNORE,
        children![(
            text(label, TextRole::Caption),
            crate::slider_extra::SliderReadout
        )],
    )
}

// Internal part markers (children styled from their owner).
#[derive(Component)]
pub(crate) struct TogglePart;
#[derive(Component)]
pub(crate) struct ProgressFill;
/// The Material 3 stop dot at the end of a bar's track.
#[derive(Component)]
pub(crate) struct ProgressStop;
#[derive(Component)]
pub(crate) struct SliderFill;
/// A slider's thumb; `true` for the low thumb of a range slider.
#[derive(Component)]
pub(crate) struct SliderThumb(pub(crate) bool);
#[derive(Component)]
pub(crate) struct TabIndicator;
#[derive(Component)]
pub(crate) struct ListMarker;
#[derive(Component)]
pub(crate) struct InputText;
/// The one tooltip popup [`UiTooltip`] shows: an absolute, themed surface that follows the
/// pointer. Public so an app can find it (to restyle or test it).
#[derive(Component)]
pub struct TooltipPopup;

/// The z index of the tooltip popup: above every other overlay dodai draws (menus and effects
/// use 1000), so a tooltip is never hidden by the thing it describes.
pub const TOOLTIP_Z: i32 = 1100;
const _: () = assert!(TOOLTIP_Z > 1000, "menus and effects are at 1000");
#[derive(Component)]
pub(crate) struct TooltipText;

/// Something a control reported.
#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub struct ControlEvent {
    /// Source entity.
    pub entity: Entity,
    /// What happened.
    pub kind: ControlKind,
}

/// Kind of [`ControlEvent`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ControlKind {
    /// Pressed (spec event `click`).
    Click,
    /// Switch/checkbox/radio now has this state (spec event `toggle`).
    Toggle(bool),
    /// A tab, row, option or segment became the chosen one (spec event `select`).
    Select,
    /// An item of a sub-menu was chosen: the row it hangs from, then the item (spec event
    /// `select_sub`).
    SelectSub(usize, usize),
    /// The close cross of a tab was pressed; the app despawns it (spec event `close`).
    Close,
    /// A data table was sorted (spec event `sort`); read the table's `UiDataTable::sort`.
    Sort,
    /// A tag chip was removed (spec event `remove`); the chip despawns itself.
    Remove,
    /// An overlay was dismissed with Escape (spec event `dismiss`); the overlay despawns itself.
    Dismiss,
    /// The "+" of a tab row was pressed; the app spawns the new tab (spec event `add`).
    Add,
    /// A slider, knob or stepper value changed (spec event `change`).
    Change(f32),
    /// A range slider's thumbs moved to `(low, high)` (spec event `change`).
    ChangeRange(f32, f32),
    /// Text input content changed (spec event `change`).
    ChangeText,
    /// A countdown reached zero (spec event `finish`).
    Finish,
    /// The visible month of a date picker changed: year and month (spec event `month`).
    Month(i32, u32),
    /// The time of a picker changed: hour and minute (spec events `time`, `start_time`,
    /// `end_time`).
    Time(u32, u32),
    /// A code was filled in completely (spec event `complete`).
    Complete,
    /// A command was run, by index into the palette's commands (spec event `run`).
    Run(usize),
    /// A field was submitted with Enter (spec event `submit`).
    Submit,
}

fn abs_fill() -> Node {
    Node {
        position_type: PositionType::Absolute,
        ..default()
    }
}

/// Themed text.
pub fn text(raw: impl Into<String>, role: TextRole) -> impl Bundle {
    let raw = raw.into();
    (
        Text::new(raw.clone()),
        TextFont::default(),
        TextColor::default(),
        UiText { raw, role },
    )
}

/// Heading text.
pub fn heading(raw: impl Into<String>) -> impl Bundle {
    text(raw, TextRole::Heading)
}
/// Label text.
pub fn label(raw: impl Into<String>) -> impl Bundle {
    text(raw, TextRole::Label)
}
/// Muted text.
pub fn muted(raw: impl Into<String>) -> impl Bundle {
    text(raw, TextRole::Muted)
}
/// Monospace-role text.
pub fn mono(raw: impl Into<String>) -> impl Bundle {
    text(raw, TextRole::Mono)
}
/// Body text.
pub fn body(raw: impl Into<String>) -> impl Bundle {
    text(raw, TextRole::Body)
}

/// A themed icon: Material Symbols on rounded themes, the Cyberpunk pack (or
/// faceted Material) elsewhere. Rasterised to an `ImageNode` by the plugin and
/// tinted with the inherited [`Foreground`] (or the theme text colour).
#[cfg(feature = "icons")]
#[derive(Component, Debug, Clone, PartialEq)]
pub struct UiIcon {
    pub icon: dodai_icons::IconId,
    pub size: u32,
    pub filled: bool,
    /// A derived Cyberpunk variant (`wifi-off`, `heart-add`) of the hand-drawn icon.
    pub modifier: Option<dodai_icons::Modifier>,
    /// Stroke width on the 24 grid (stroked packs only); `None`: the pack's own.
    pub weight: Option<f32>,
    /// Forces this pack instead of following the theme.
    pub pack: Option<dodai_icons::Pack>,
}

/// Icon `icon` at `size` px.
#[cfg(feature = "icons")]
pub fn icon(icon: dodai_icons::IconId, size: u32) -> impl Bundle {
    (
        UiIcon {
            icon,
            size,
            filled: false,
            modifier: None,
            weight: None,
            pack: None,
        },
        Node {
            width: Val::Px(size as f32),
            height: Val::Px(size as f32),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

/// Which of the design's icon sizes (`Sizes::icon_sm`, `Sizes::icon`) an icon takes; set by
/// [`icon_sm`] and [`icon_std`], and kept in step with the theme (density) by the plugin.
#[cfg(feature = "icons")]
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconScale {
    /// Inline with text and in compact controls.
    Small,
    /// The standard icon.
    Standard,
}

/// An icon at the design's small icon size.
#[cfg(feature = "icons")]
pub fn icon_sm(id: dodai_icons::IconId) -> impl Bundle {
    (icon(id, 14), IconScale::Small)
}

/// An icon at the design's standard icon size.
#[cfg(feature = "icons")]
pub fn icon_std(id: dodai_icons::IconId) -> impl Bundle {
    (icon(id, 20), IconScale::Standard)
}

/// A dashboard symbol (vehicle, aviation, medical, military, industrial), drawn in the active
/// design's own style and coloured by what it reports (or the inherited [`Foreground`]).
#[cfg(feature = "symbols")]
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct UiSymbol {
    pub symbol: dodai_icons::symbol::Symbol,
    pub size: u32,
    pub state: Option<dodai_core::SymbolState>,
}

/// Symbol `symbol` at `size` px.
#[cfg(feature = "symbols")]
pub fn symbol(symbol: dodai_icons::symbol::Symbol, size: u32) -> impl Bundle {
    (
        UiSymbol {
            symbol,
            size,
            state: None,
        },
        Node {
            width: Val::Px(size as f32),
            height: Val::Px(size as f32),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

/// Symbol `symbol` at `size` px, lit in the colour of `state`.
#[cfg(feature = "symbols")]
pub fn symbol_state(
    symbol: dodai_icons::symbol::Symbol,
    size: u32,
    state: dodai_core::SymbolState,
) -> impl Bundle {
    (
        UiSymbol {
            symbol,
            size,
            state: Some(state),
        },
        Node {
            width: Val::Px(size as f32),
            height: Val::Px(size as f32),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

/// Everything a button can be, built up with chained setters and spawned with
/// [`ButtonSpec::bundle`].
#[derive(Debug, Clone)]
pub struct ButtonSpec {
    label: String,
    variant: ButtonVariant,
    size: dodai_core::ControlSize,
    square: bool,
    disabled: bool,
    crop: Option<dodai_core::Crop>,
    #[cfg(feature = "icons")]
    icon: Option<dodai_icons::IconId>,
}

impl ButtonSpec {
    /// A medium button.
    pub fn new(label: impl Into<String>, variant: ButtonVariant) -> Self {
        Self {
            label: label.into(),
            variant,
            size: dodai_core::ControlSize::Medium,
            square: false,
            disabled: false,
            crop: None,
            #[cfg(feature = "icons")]
            icon: None,
        }
    }

    /// Replace the variant of `spec`.
    pub fn from_parts(mut spec: Self, variant: ButtonVariant) -> Self {
        spec.variant = variant;
        spec
    }

    /// Crop this end the way the design crops buttons.
    pub fn crop(mut self, end: dodai_core::Crop) -> Self {
        self.crop = Some(end);
        self
    }

    /// Size step.
    pub fn size(mut self, size: dodai_core::ControlSize) -> Self {
        self.size = size;
        self
    }

    /// Square corners.
    pub fn square(mut self, square: bool) -> Self {
        self.square = square;
        self
    }

    /// Ignore input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// A leading icon (the whole button when the label is empty).
    #[cfg(feature = "icons")]
    pub fn icon(mut self, icon: dodai_icons::IconId) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let icon_only = self.label.is_empty();
        let label = self.label.clone();
        let size = self.size;
        #[cfg(feature = "icons")]
        let icon = self.icon;
        (
            UiButton {
                variant: self.variant,
                disabled: self.disabled,
                size: self.size,
                square: self.square,
                icon_only,
                crop: self.crop,
            },
            crate::glass::UiGlass::of(dodai_core::SurfaceClass::Button),
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(6.0),
                flex_shrink: 0.0,
                ..default()
            },
            Children::spawn(SpawnWith(move |parent: &mut ChildSpawner| {
                parent
                    .spawn((
                        CropTick,
                        Node {
                            position_type: PositionType::Absolute,
                            display: Display::None,
                            flex_direction: FlexDirection::Column,
                            ..default()
                        },
                    ))
                    .with_children(|t| {
                        for _ in 0..2 {
                            t.spawn((CropBar, Node::default(), BackgroundColor::default()));
                        }
                    });
                #[cfg(feature = "icons")]
                if let Some(i) = icon {
                    parent.spawn(crate::widgets::icon(i, 18));
                }
                if !label.is_empty() {
                    parent.spawn((text(label, TextRole::Control), ButtonLabel(size)));
                }
            })),
        )
    }
}

/// Button.
pub fn button(label: impl Into<String>, variant: ButtonVariant) -> impl Bundle {
    ButtonSpec::new(label, variant).bundle()
}

/// Disabled button.
pub fn button_disabled(label: impl Into<String>, variant: ButtonVariant) -> impl Bundle {
    ButtonSpec::new(label, variant).disabled(true).bundle()
}

/// Panel (card) with a title; add content with `.with_children`. Add your own
/// `Node` (width etc.) next to it: `(panel("T"), Node { width: px(300), ..default() })`.
pub fn panel(title: &str) -> impl Bundle + use<> {
    (
        UiPanel::default(),
        crate::surface::SurfaceFramed::default(),
        crate::glass::UiGlass::of(dodai_core::SurfaceClass::Panel),
        children![text(title.to_string(), TextRole::Control)],
    )
}

/// Panel (card) without a title.
pub fn panel_untitled() -> impl Bundle {
    (
        UiPanel::default(),
        crate::surface::SurfaceFramed::default(),
        crate::glass::UiGlass::of(dodai_core::SurfaceClass::Panel),
    )
}

/// Tag / badge.
pub fn tag(label: impl Into<String>, tone: Tone, solid: bool) -> impl Bundle {
    (
        UiTag { tone, solid },
        Node {
            align_items: AlignItems::Center,
            align_self: AlignSelf::FlexStart,
            ..default()
        },
        children![text(label, TextRole::ControlSmall)],
    )
}

/// One tab.
pub fn tab(label: impl Into<String>, active: bool) -> impl Bundle {
    (
        UiTab { active },
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![
            text(label, TextRole::Control),
            (
                TabIndicator,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    height: Val::Px(2.0),
                    ..default()
                },
                BackgroundColor::default(),
            )
        ],
    )
}

#[cfg(feature = "icons")]
fn close_glyph() -> impl Bundle {
    icon_sm(dodai_icons::IconId::Close)
}

#[cfg(not(feature = "icons"))]
fn close_glyph() -> impl Bundle {
    text("\u{00d7}", TextRole::Control)
}

/// The "+" tab that adds a tab: a plus icon.
fn tab_add() -> impl Bundle {
    (
        UiTab { active: false },
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![
            plus_glyph(),
            (
                TabIndicator,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    height: Val::Px(2.0),
                    ..default()
                },
                BackgroundColor::default(),
            )
        ],
    )
}

#[cfg(feature = "icons")]
fn plus_glyph() -> impl Bundle {
    icon_sm(dodai_icons::IconId::Plus)
}

#[cfg(not(feature = "icons"))]
fn plus_glyph() -> impl Bundle {
    text("+", TextRole::Control)
}

/// One tab with a close cross after the label.
pub fn tab_closable(label: impl Into<String>, active: bool) -> impl Bundle {
    (
        UiTab { active },
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(8.0),
            ..default()
        },
        children![
            text(label, TextRole::Control),
            (
                TabClose,
                Node {
                    align_items: AlignItems::Center,
                    ..default()
                },
                children![close_glyph()],
            ),
            (
                TabIndicator,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    height: Val::Px(2.0),
                    ..default()
                },
                BackgroundColor::default(),
            )
        ],
    )
}

/// [`tabs`] with editing: `closable` gives every tab a close cross ([`TabClose`]), `addable`
/// appends a "+" tab ([`TabAdd`]). Listen for [`ControlKind::Close`] and
/// [`ControlKind::Add`] and spawn or despawn the tabs yourself.
pub fn tabs_editable(
    labels: &[&str],
    active: usize,
    closable: bool,
    addable: bool,
) -> impl Bundle + use<> {
    type Spawn = Box<dyn FnOnce(&mut ChildSpawner) + Send + Sync>;
    let mut items: Vec<Spawn> = Vec::new();
    for (i, l) in labels.iter().enumerate() {
        let l = l.to_string();
        items.push(Box::new(move |c: &mut ChildSpawner| {
            if closable {
                c.spawn(tab_closable(l, i == active));
            } else {
                c.spawn(tab(l, i == active));
            }
        }));
    }
    if addable {
        items.push(Box::new(|c: &mut ChildSpawner| {
            c.spawn((tab_add(), TabAdd));
        }));
    }
    (
        UiTabs,
        Node {
            flex_direction: FlexDirection::Row,
            ..default()
        },
        Children::spawn(SpawnWith(move |c: &mut ChildSpawner| {
            for f in items {
                f(c);
            }
        })),
    )
}

/// Tab row; the tab at `active` starts selected.
pub fn tabs(labels: &[&str], active: usize) -> impl Bundle + use<> {
    let items: Vec<_> = labels
        .iter()
        .enumerate()
        .map(|(i, l)| tab(l.to_string(), i == active))
        .collect();
    (
        UiTabs,
        Node {
            flex_direction: FlexDirection::Row,
            ..default()
        },
        Children::spawn(SpawnIter(items.into_iter())),
    )
}

pub(crate) fn toggle(kind: ToggleKind, on: bool, disabled: bool) -> impl Bundle {
    (
        UiToggle { kind, on, disabled },
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..default()
        },
        children![(
            TogglePart,
            abs_fill(),
            Surface::default(),
            ThumbGlide::default()
        )],
    )
}

/// Switch.
pub fn switch(on: bool) -> impl Bundle {
    toggle(ToggleKind::Switch, on, false)
}
/// Checkbox.
pub fn checkbox(on: bool) -> impl Bundle {
    toggle(ToggleKind::Checkbox, on, false)
}
/// Radio button (exclusive among its siblings).
pub fn radio(on: bool) -> impl Bundle {
    toggle(ToggleKind::Radio, on, false)
}
/// Disabled variant of any toggle.
pub fn toggle_disabled(kind: ToggleKind, on: bool) -> impl Bundle {
    toggle(kind, on, true)
}

/// Progress bar, full width.
pub fn progress(value: f32, tone: Option<Tone>) -> impl Bundle {
    (
        UiProgress {
            value: value.clamp(0.0, 1.0),
            tone,
            weight: Default::default(),
        },
        Node {
            width: Val::Percent(100.0),
            ..default()
        },
        children![
            (
                ProgressFill,
                Node {
                    height: Val::Percent(100.0),
                    ..default()
                },
                Surface::default(),
            ),
            (
                ProgressStop,
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(dodai_core::busy::m3::STOP),
                    height: Val::Px(dodai_core::busy::m3::STOP),
                    display: Display::None,
                    ..default()
                },
                Surface::default(),
            )
        ],
    )
}

/// Slider, full width.
pub fn slider(value: f32, min: f32, max: f32) -> impl Bundle {
    (
        UiSlider {
            value,
            min,
            max,
            vertical: false,
            lo: None,
        },
        Node {
            width: Val::Percent(100.0),
            align_items: AlignItems::Center,
            ..default()
        },
        children![
            (
                SliderFill,
                Node {
                    height: Val::Percent(100.0),
                    ..default()
                },
                Surface::default(),
            ),
            (
                SliderThumb(false),
                abs_fill(),
                Surface::default(),
                ZIndex(1)
            ),
        ],
    )
}

/// Slider running bottom to top, `length` px tall.
pub fn vertical_slider(value: f32, min: f32, max: f32, length: f32) -> impl Bundle {
    (
        UiSlider {
            value,
            min,
            max,
            vertical: true,
            lo: None,
        },
        Node {
            height: Val::Px(length),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::FlexEnd,
            align_items: AlignItems::Stretch,
            ..default()
        },
        children![
            (
                SliderFill,
                Node {
                    width: Val::Percent(100.0),
                    ..default()
                },
                Surface::default(),
            ),
            (
                SliderThumb(false),
                abs_fill(),
                Surface::default(),
                ZIndex(1)
            ),
        ],
    )
}

/// Two-thumb slider picking `lo..=hi`, full width (or `length` px tall, bottom to top, when
/// `vertical`).
pub fn range_slider(lo: f32, hi: f32, min: f32, max: f32, vertical: Option<f32>) -> impl Bundle {
    let (lo, hi) = (lo.min(hi), hi.max(lo));
    let fill = match vertical {
        Some(_) => Node {
            width: Val::Percent(100.0),
            ..default()
        },
        None => Node {
            height: Val::Percent(100.0),
            ..default()
        },
    };
    let node = match vertical {
        Some(length) => Node {
            height: Val::Px(length),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::FlexEnd,
            align_items: AlignItems::Stretch,
            ..default()
        },
        None => Node {
            width: Val::Percent(100.0),
            align_items: AlignItems::Center,
            ..default()
        },
    };
    (
        UiSlider {
            value: hi,
            min,
            max,
            vertical: vertical.is_some(),
            lo: Some(lo),
        },
        node,
        children![
            (SliderFill, fill, Surface::default()),
            (SliderThumb(true), abs_fill(), Surface::default(), ZIndex(1)),
            (
                SliderThumb(false),
                abs_fill(),
                Surface::default(),
                ZIndex(1)
            ),
        ],
    )
}

/// Text input showing bullets instead of its characters.
pub fn password_input(placeholder: impl Into<String>) -> impl Bundle {
    text_field(placeholder, true, 1)
}

/// Multi-line text input showing `lines` lines.
pub fn text_area(placeholder: impl Into<String>, lines: u8) -> impl Bundle {
    text_field(placeholder, false, lines)
}

/// Text input.
pub fn text_input(placeholder: impl Into<String>) -> impl Bundle {
    text_field(placeholder, false, 1)
}

pub(crate) fn text_field(placeholder: impl Into<String>, masked: bool, lines: u8) -> impl Bundle {
    text_field_with(placeholder, masked, lines, |_| {})
}

/// A text input whose [`Node`] is adjusted by `tweak` (width, grow, ...).
pub(crate) fn text_input_with(
    placeholder: impl Into<String>,
    tweak: impl FnOnce(&mut Node),
) -> impl Bundle {
    text_field_with(placeholder, false, 1, tweak)
}

fn text_field_with(
    placeholder: impl Into<String>,
    masked: bool,
    lines: u8,
    tweak: impl FnOnce(&mut Node),
) -> impl Bundle {
    let mut node = Node {
        align_items: AlignItems::Center,
        overflow: Overflow::clip(),
        ..default()
    };
    tweak(&mut node);
    (
        UiTextInput {
            value: String::new(),
            placeholder: placeholder.into(),
            masked,
            lines,
        },
        // Input fields take part in the glass the surface gives them.
        crate::glass::UiGlass::of(dodai_core::SurfaceClass::Input),
        node,
        children![(
            InputText,
            text("", TextRole::Content),
            Foreground::default(),
        )],
    )
}

/// Selectable list row.
pub fn list_item(label: impl Into<String>, selected: bool) -> impl Bundle {
    (
        UiListItem { selected },
        Node {
            align_items: AlignItems::Center,
            ..default()
        },
        children![
            text(label, TextRole::Content),
            (
                ListMarker,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    width: Val::Px(3.0),
                    ..default()
                },
                BackgroundColor::default(),
            )
        ],
    )
}

/// Horizontal divider.
pub fn divider() -> impl Bundle {
    (
        UiDivider::default(),
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(1.0),
            ..default()
        },
        BackgroundColor::default(),
    )
}

/// Vertical divider.
pub fn divider_vertical() -> impl Bundle {
    (
        UiDivider { vertical: true },
        Node {
            width: Val::Px(1.0),
            align_self: AlignSelf::Stretch,
            ..default()
        },
        BackgroundColor::default(),
    )
}

#[cfg(test)]
mod slider_tests {
    use super::*;

    fn s(vertical: bool) -> UiSlider {
        UiSlider {
            value: 0.0,
            min: 0.0,
            max: 10.0,
            vertical,
            lo: None,
        }
    }

    #[test]
    fn a_horizontal_slider_reads_left_to_right() {
        assert_eq!(s(false).value_at(Vec2::new(-0.5, 0.0)), 0.0);
        assert_eq!(s(false).value_at(Vec2::new(0.0, 0.3)), 5.0);
        assert_eq!(s(false).value_at(Vec2::new(0.5, 0.0)), 10.0);
        assert_eq!(s(false).value_at(Vec2::new(9.0, 0.0)), 10.0);
    }

    #[test]
    fn a_vertical_slider_reads_bottom_to_top() {
        assert_eq!(s(true).value_at(Vec2::new(0.0, 0.5)), 0.0);
        assert_eq!(s(true).value_at(Vec2::new(0.4, 0.0)), 5.0);
        assert_eq!(s(true).value_at(Vec2::new(0.0, -0.5)), 10.0);
        assert_eq!(s(true).value_at(Vec2::new(0.0, -9.0)), 10.0);
    }
}
