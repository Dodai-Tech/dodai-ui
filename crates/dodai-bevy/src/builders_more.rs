//! More spec-named builders (see `builders.rs` and `docs/NAMING.md`).

#![allow(clippy::new_without_default)]

use bevy::prelude::Bundle;

/// An orientation gizmo.
pub struct AxisGizmo {
    size: f32,
    axes: Vec<crate::gizmo::AxisId>,
}

impl AxisGizmo {
    /// A new one. Content: size (the side in px).
    pub fn new(size: f32) -> Self {
        Self {
            size,
            axes: crate::gizmo::AxisId::DEFAULT.to_vec(),
        }
    }
    /// Side of the round gizmo in px (default 130).
    #[must_use]
    pub fn size(mut self, px: f32) -> Self {
        self.size = px;
        self
    }
    /// Which axes to show (default +X, +Y, +Z, -X, -Y).
    #[must_use]
    pub fn axes(mut self, axes: impl IntoIterator<Item = crate::gizmo::AxisId>) -> Self {
        self.axes = axes.into_iter().collect();
        self
    }
    /// The bundle to spawn. The home button and dragging report through `GizmoEvent`
    /// (`GizmoKind::Home`, `GizmoKind::Drag`).
    pub fn bundle(self) -> impl Bundle {
        crate::gizmo::axis_gizmo_with(self.size, &self.axes)
    }
}

/// Items scrolled horizontally.
pub struct Carousel {
    items: Vec<String>,
    visible: usize,
    disabled: bool,
    selected: usize,
    layout: dodai_core::paging::CarouselLayout,
    item_width: Option<f32>,
    item_height: Option<f32>,
    width: Option<f32>,
    fill: bool,
    motion: Option<dodai_core::motion::Motion>,
}

impl Carousel {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            visible: 3,
            disabled: false,
            selected: 0,
            layout: dodai_core::paging::CarouselLayout::Uncontained,
            item_width: None,
            item_height: None,
            width: None,
            fill: false,
            motion: None,
        }
    }
    /// One item of the carousel.
    #[must_use]
    pub fn item(mut self, item: impl Into<String>) -> Self {
        self.items.push(item.into());
        self
    }
    /// How many items show at once.
    #[must_use]
    pub fn visible(mut self, visible: usize) -> Self {
        self.visible = visible;
        self
    }
    /// Disable paging.
    #[must_use]
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// The first item shown.
    #[must_use]
    pub fn selected(mut self, i: usize) -> Self {
        self.selected = i;
        self
    }
    /// Item arrangement; the contained layouts ignore `visible` and `item_width`.
    #[must_use]
    pub fn layout(mut self, l: dodai_core::paging::CarouselLayout) -> Self {
        self.layout = l;
        self
    }
    /// Width of each item in px.
    #[must_use]
    pub fn item_width(mut self, px: f32) -> Self {
        self.item_width = Some(px);
        self
    }
    /// Item height in px.
    #[must_use]
    pub fn item_height(mut self, px: f32) -> Self {
        self.item_height = Some(px);
        self
    }
    /// Total width of the row in px.
    #[must_use]
    pub fn width(mut self, px: f32) -> Self {
        self.width = Some(px);
        self
    }
    /// Items share the width of the row, ignoring `item_width`.
    #[must_use]
    pub fn fill(mut self, on: bool) -> Self {
        self.fill = on;
        self
    }
    /// Pace and easing of paging.
    #[must_use]
    pub fn motion(mut self, m: dodai_core::motion::Motion) -> Self {
        self.motion = Some(m);
        self
    }
    /// The bundle to spawn. Listen for `ControlKind::Select` when the arrows page it.
    pub fn bundle(self) -> impl Bundle {
        let labels = self.items.iter().map(String::as_str).collect::<Vec<&str>>();
        let carousel = crate::data::carousel(&labels, self.visible);
        let (selected, width) = (self.selected, self.width);
        (
            carousel,
            crate::data::UiCarouselLayout {
                layout: self.layout,
                item_width: self.item_width,
                width: self.width,
                fill: self.fill,
                item_height: self.item_height,
            },
            crate::disabled::UiDisabled(self.disabled),
            crate::pace::UiMotion(self.motion),
            crate::deferred::Deferred::new(move |e| {
                if let Some(mut c) = e.get_mut::<crate::data::UiCarousel>() {
                    c.start = selected.min(c.len.saturating_sub(c.visible));
                }
                if let (Some(w), Some(mut n)) = (width, e.get_mut::<bevy::prelude::Node>()) {
                    n.width = bevy::prelude::Val::Px(w);
                }
            }),
        )
    }
}

/// A live clock: an analogue dial or a digital readout.
pub struct Clock {
    size: f32,
    face: dodai_core::clock_math::ClockFace,
    seconds: bool,
    digital: bool,
    offset: i32,
}

impl Clock {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            size: 160.0,
            face: dodai_core::clock_math::ClockFace::Analog,
            seconds: true,
            digital: true,
            offset: 0,
        }
    }
    /// Side in px.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    /// The face: `Analog` a dial, `Digital` the readout alone, `Auto` follows the design.
    #[must_use]
    pub fn face(mut self, face: dodai_core::clock_math::ClockFace) -> Self {
        self.face = face;
        self
    }
    /// Show the second hand (default on).
    #[must_use]
    pub fn seconds(mut self, on: bool) -> Self {
        self.seconds = on;
        self
    }
    /// Show `HH:MM:SS` under the dial (default on).
    #[must_use]
    pub fn digital(mut self, on: bool) -> Self {
        self.digital = on;
        self
    }
    /// Offset from UTC in minutes (default 0 = UTC).
    #[must_use]
    pub fn utc_offset_minutes(mut self, minutes: i32) -> Self {
        self.offset = minutes;
        self
    }
    /// Use this machine's time zone.
    #[must_use]
    pub fn local(mut self) -> Self {
        self.offset = crate::time::local_utc_offset_minutes();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        (
            crate::time::clock(self.size),
            crate::time::ClockSettings {
                face: self.face,
                seconds: self.seconds,
                digital: self.digital,
                offset: self.offset,
            },
        )
    }
}

/// A floating button that fans out actions.
pub struct FabMenu {
    items: Vec<String>,
}

impl FabMenu {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }
    /// The actions.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self.items.iter().map(String::as_str).collect::<Vec<&str>>();
            crate::overlay::fab_menu(&o)
        }
    }
}

/// A number that counts up to a target.
pub struct CountUp {
    value: f32,
    prefix: String,
    suffix: String,
    decimals: Option<usize>,
    size: Option<f32>,
}

impl CountUp {
    /// A new one. Content: value.
    pub fn new(value: f32) -> Self {
        Self {
            value,
            prefix: String::new(),
            suffix: String::new(),
            decimals: None,
            size: None,
        }
    }
    /// Text before the number.
    #[must_use]
    pub fn prefix(mut self, text: impl Into<String>) -> Self {
        self.prefix = text.into();
        self
    }
    /// Text after the number.
    #[must_use]
    pub fn suffix(mut self, text: impl Into<String>) -> Self {
        self.suffix = text.into();
        self
    }
    /// Digits after the decimal point.
    #[must_use]
    pub fn decimals(mut self, digits: usize) -> Self {
        self.decimals = Some(digits);
        self
    }
    /// Font size in px (default: the theme's large size).
    #[must_use]
    pub fn size(mut self, px: f32) -> Self {
        self.size = Some(px);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let mut count = crate::time::UiCountUp::to(self.value);
        count.prefix = self.prefix;
        count.suffix = self.suffix;
        count.decimals = self.decimals;
        (
            crate::time::count_up_with(count),
            crate::time::CountSize(self.size),
        )
    }
}

/// Counts up with laps.
pub struct Stopwatch {
    max_laps: usize,
}

impl Stopwatch {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self { max_laps: 5 }
    }
    /// How many of the newest laps to list (default 5).
    #[must_use]
    pub fn max_laps(mut self, n: usize) -> Self {
        self.max_laps = n;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        (
            crate::time::stopwatch(),
            crate::time::StopwatchSettings(self.max_laps),
        )
    }
}

/// Counts down.
pub struct Timer {
    total_ms: u64,
    size: Option<f32>,
}

impl Timer {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            total_ms: 5 * 60_000,
            size: None,
        }
    }
    /// Duration in seconds.
    #[must_use]
    pub fn seconds(mut self, seconds: u64) -> Self {
        self.total_ms = seconds * 1000;
        self
    }
    /// Duration in minutes.
    #[must_use]
    pub fn minutes(mut self, minutes: u64) -> Self {
        self.total_ms = minutes * 60_000;
        self
    }
    /// Width in px.
    #[must_use]
    pub fn size(mut self, px: f32) -> Self {
        self.size = Some(px);
        self
    }
    /// The bundle to spawn. Listen for `ControlKind::Finish` when it reaches zero.
    pub fn bundle(self) -> impl Bundle {
        (
            crate::time::timer_ms(self.total_ms),
            crate::time::TimerWidth(self.size),
        )
    }
}

/// Tap to measure a tempo.
pub struct TapTempo {
    beats: usize,
}

impl TapTempo {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self { beats: 4 }
    }
    /// Beats per bar in the metronome lights (default 4).
    #[must_use]
    pub fn beats(mut self, beats: usize) -> Self {
        self.beats = beats;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::time::tap_tempo_beats(self.beats)
    }
}

/// A scene to frost behind: a picture with glass panels over it.
pub struct FrostedScene {
    id: String,
    width: f32,
    height: f32,
    pixels: Option<(u32, u32, Vec<u8>)>,
    radius: Option<f32>,
    panels: Vec<(f32, f32, f32, f32, String)>,
}

impl FrostedScene {
    /// A new one. Content: width, height.
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            id: String::new(),
            width,
            height,
            pixels: None,
            radius: None,
            panels: Vec::new(),
        }
    }
    /// A scene over a generated picture in the theme's colours. `id` keys the cache.
    pub fn mesh(id: impl Into<String>, width: f32, height: f32) -> Self {
        Self {
            id: id.into(),
            ..Self::new(width, height)
        }
    }
    /// A scene over a picture of 4-byte pixels of exactly `width`×`height` pixels.
    pub fn pixels(id: impl Into<String>, width: u32, height: u32, rgba: Vec<u8>) -> Self {
        Self {
            id: id.into(),
            pixels: Some((width, height, rgba)),
            ..Self::new(width as f32, height as f32)
        }
    }
    /// Corner radius of the panels (default: the theme's).
    #[must_use]
    pub fn radius(mut self, r: f32) -> Self {
        self.radius = Some(r);
        self
    }
    /// A glass panel at `(x, y)` of `(w, h)` px over the picture, holding `content`.
    #[must_use]
    pub fn panel(mut self, x: f32, y: f32, w: f32, h: f32, content: impl Into<String>) -> Self {
        self.panels.push((x, y, w, h, content.into()));
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let (w, h, pixels, radius, panels) = (
            self.width,
            self.height,
            self.pixels,
            self.radius,
            self.panels,
        );
        let mesh = pixels.is_none() && !self.id.is_empty();
        (
            crate::effects::frosted_scene(w, h),
            crate::deferred::Deferred::new(move |e| {
                use bevy::asset::RenderAssetUsages;
                use bevy::prelude::{Assets, BorderRadius, Image, ImageNode, Node, Val};
                use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
                let theme = e
                    .world()
                    .resource::<crate::theme::DodaiTheme>()
                    .palette
                    .clone();
                let (pw, ph, data) = match pixels {
                    Some(p) => p,
                    None if mesh => {
                        // A diagonal blend of the theme's primary and secondary colours.
                        let (pw, ph) = (96u32, 64u32);
                        let (a, b) = (theme.primary, theme.secondary);
                        let mut d = Vec::with_capacity((pw * ph * 4) as usize);
                        for y in 0..ph {
                            for x in 0..pw {
                                let t = (x as f32 / pw as f32 + y as f32 / ph as f32) / 2.0;
                                let mix = |p: u8, q: u8| {
                                    (f32::from(p) * (1.0 - t) + f32::from(q) * t) as u8
                                };
                                d.extend([mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b), 255]);
                            }
                        }
                        (pw, ph, d)
                    }
                    None => (0, 0, Vec::new()),
                };
                if pw > 0 && data.len() == (pw * ph * 4) as usize {
                    let handle = e.world_scope(|world| {
                        world.resource_mut::<Assets<Image>>().add(Image::new(
                            Extent3d {
                                width: pw,
                                height: ph,
                                depth_or_array_layers: 1,
                            },
                            TextureDimension::D2,
                            data,
                            TextureFormat::Rgba8UnormSrgb,
                            RenderAssetUsages::default(),
                        ))
                    });
                    e.insert(ImageNode::new(handle));
                }
                let me = e.id();
                e.world_scope(|world| {
                    for (x, y, pw, ph, content) in panels {
                        let panel = world
                            .spawn((
                                crate::effects::frosted_panel(x, y, pw, ph),
                                bevy::prelude::children![crate::widgets::text(
                                    content,
                                    crate::widgets::TextRole::Body
                                )],
                            ))
                            .id();
                        if let (Some(r), Some(mut n)) = (radius, world.get_mut::<Node>(panel)) {
                            n.border_radius = BorderRadius::all(Val::Px(r));
                        }
                        world.entity_mut(me).add_child(panel);
                    }
                });
            }),
        )
    }
}

/// A pulsing indicator.
pub struct LoadingIndicator {
    size: f32,
    contained: bool,
    cycle: Option<f32>,
}

impl LoadingIndicator {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            size: 32.0,
            contained: false,
            cycle: None,
        }
    }
    /// Draw inside a filled container.
    #[must_use]
    pub fn contained(mut self, on: bool) -> Self {
        self.contained = on;
        self
    }
    /// Override the cycle duration.
    #[must_use]
    pub fn motion(mut self, m: dodai_core::motion::Motion) -> Self {
        self.cycle = Some(m.duration.as_secs_f32());
        self
    }
    /// Side in px.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    /// Spawn it (a container disc with the spinner inside when `contained`).
    pub fn spawn<'a>(
        self,
        commands: &'a mut bevy::prelude::Commands,
    ) -> bevy::ecs::system::EntityCommands<'a> {
        use bevy::prelude::*;
        let pace = crate::pace::UiPace::new(dodai_core::motion::Playback::Loop, self.cycle);
        if !self.contained {
            let mut e = commands.spawn(crate::form::loading_indicator(self.size));
            e.insert(pace);
            return e;
        }
        let spinner = commands
            .spawn((crate::form::loading_indicator(self.size), pace))
            .id();
        let mut e = commands.spawn((
            crate::surface::Surface::default(),
            crate::kit::UiContainerFill,
            Node {
                width: Val::Px(self.size * 1.5),
                height: Val::Px(self.size * 1.5),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            },
        ));
        e.add_child(spinner);
        e
    }
}

/// A keyboard key.
pub struct Kbd {
    key: String,
    corners: Option<dodai_core::Corners>,
}

impl Kbd {
    /// A new one. Content: key.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            corners: None,
        }
    }
    /// Cut (or round) only these corners instead of the design's.
    #[must_use]
    pub fn corners(mut self, c: dodai_core::Corners) -> Self {
        self.corners = Some(c);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let corners = self.corners;
        (
            crate::components::kbd(self.key),
            crate::deferred::Deferred::new(move |e| {
                if let Some(c) = corners {
                    e.insert(crate::surface::SurfaceShape {
                        corners: Some(c),
                        radii: None,
                    });
                }
            }),
        )
    }
}

/// A rotary control.
pub struct Knob {
    disabled: bool,
    value: f32,
    min: f32,
    max: f32,
    size: f32,
    step: Option<f32>,
}

impl Knob {
    /// A new one. Content: value.
    pub fn new(value: f32) -> Self {
        Self {
            disabled: false,
            value,
            min: 0.0,
            max: 1.0,
            size: 64.0,
            step: None,
        }
    }
    /// Lowest value.
    #[must_use]
    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }
    /// Highest value.
    #[must_use]
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }
    /// Value range.
    #[must_use]
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }
    /// Snap to multiples of `step` from the minimum.
    #[must_use]
    pub fn step(mut self, step: f32) -> Self {
        self.step = Some(step);
        self
    }
    /// Side in px.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    /// Ignore the pointer and keyboard.
    #[must_use]
    pub fn disabled(mut self, on: bool) -> Self {
        self.disabled = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let step = self.step;
        (
            crate::knob::knob(self.value, self.min, self.max, self.size),
            crate::disabled::UiDisabled(self.disabled),
            crate::deferred::Deferred::new(move |e| {
                if let Some(mut k) = e.get_mut::<crate::knob::UiKnob>() {
                    k.step = step;
                }
            }),
        )
    }
}

/// A number with plus and minus.
pub struct NumberStepper {
    value: f32,
    min: f32,
    max: f32,
    step: f32,
}

impl NumberStepper {
    /// A new one. Content: value.
    pub fn new(value: f32) -> Self {
        Self {
            value,
            min: 0.0,
            max: 100.0,
            step: 1.0,
        }
    }
    /// Lowest value.
    #[must_use]
    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }
    /// Highest value.
    #[must_use]
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }
    /// Value range.
    #[must_use]
    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max;
        self
    }
    /// Amount per press.
    #[must_use]
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::form::number_stepper(self.value, self.min, self.max, self.step)
    }
}

/// Destinations along the bottom.
pub struct NavigationBar {
    items: Vec<String>,
    selected: usize,
}

impl NavigationBar {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            selected: 0,
        }
    }
    /// One destination.
    #[must_use]
    pub fn item(mut self, item: impl Into<String>) -> Self {
        self.items.push(item.into());
        self
    }
    /// Index of the active destination.
    #[must_use]
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self.items.iter().map(String::as_str).collect::<Vec<&str>>();
            crate::nav::navigation_bar(&o, self.selected)
        }
    }
}

/// Nested rows that open and close.
pub struct TreeView {
    items: Vec<crate::nav::TreeItem>,
    selected: Option<Vec<usize>>,
}

impl TreeView {
    /// A new one. Content: items.
    pub fn new(items: Vec<crate::nav::TreeItem>) -> Self {
        Self {
            items,
            selected: None,
        }
    }
    /// The selected item, as its path of indices from the top level down.
    #[must_use]
    pub fn selected(mut self, path: impl IntoIterator<Item = usize>) -> Self {
        self.selected = Some(path.into_iter().collect());
        self
    }
    /// The bundle to spawn.
    pub fn bundle(mut self) -> impl Bundle {
        if let Some(p) = &self.selected {
            crate::nav::TreeItem::select_path(&mut self.items, p);
        }
        crate::nav::tree_view(self.items)
    }
}

/// A tree used as navigation.
pub struct TreeNavigation {
    items: Vec<crate::nav::TreeItem>,
    selected: Option<Vec<usize>>,
}

impl TreeNavigation {
    /// A new one. Content: items.
    pub fn new(items: Vec<crate::nav::TreeItem>) -> Self {
        Self {
            items,
            selected: None,
        }
    }
    /// The leaf selected at first, as its path of indices from the top level down.
    #[must_use]
    pub fn selected(mut self, path: impl IntoIterator<Item = usize>) -> Self {
        self.selected = Some(path.into_iter().collect());
        self
    }
    /// The bundle to spawn.
    pub fn bundle(mut self) -> impl Bundle {
        if let Some(p) = &self.selected {
            crate::nav::TreeItem::select_path(&mut self.items, p);
        }
        crate::nav::tree_navigation(self.items)
    }
}

/// A tooltip with a title and body.
pub struct RichTooltip {
    title: String,
    body: String,
}

impl RichTooltip {
    /// A new one. Content: title, body.
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
        }
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::components::rich_tooltip(self.title, self.body)
    }
}

/// A tooltip in the design's own style.
pub struct DodaiTooltip {
    text: String,
}

impl DodaiTooltip {
    /// A new one. Content: text.
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
    /// The text shown on hover.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        crate::overlay::dodai_tooltip(self.text)
    }
}

/// A list that follows the scroll position.
pub struct ScrollSpy {
    sections: Vec<String>,
    pinned: Option<String>,
}

impl ScrollSpy {
    /// A new one. Content: sections.
    pub fn new(sections: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            sections: sections.into_iter().map(Into::into).collect(),
            pinned: None,
        }
    }
    /// Forces `key` current (call on click) until [`release`](Self::release).
    pub fn pin(&mut self, key: impl Into<String>) {
        self.pinned = Some(key.into());
    }
    /// Goes back to following the scroll position (call on user scroll or when the page changes).
    pub fn release(&mut self) {
        self.pinned = None;
    }
    /// The current section: the pinned one, else the last whose top (`tops`, px in document
    /// order) is at or above `offset + slack`; the first before any has been reached.
    pub fn current(&self, tops: &[f32], offset: f32, slack: f32) -> Option<usize> {
        if let Some(k) = &self.pinned {
            if let Some(i) = self.sections.iter().position(|s| s == k) {
                return Some(i);
            }
        }
        let n = tops.len().min(self.sections.len());
        (0..n)
            .rev()
            .find(|&i| tops[i] <= offset + slack)
            .or((n > 0).then_some(0))
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self
                .sections
                .iter()
                .map(String::as_str)
                .collect::<Vec<&str>>();
            crate::data::scroll_spy(&o)
        }
    }
}

/// Items that snap into place.
pub struct SnapStack {
    items: Vec<String>,
    selected: usize,
    height: f32,
    dots: bool,
    arrows: bool,
    autoplay: Option<f32>,
    motion: Option<dodai_core::motion::Motion>,
}

impl SnapStack {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            selected: 0,
            height: 200.0,
            dots: true,
            arrows: false,
            autoplay: None,
            motion: None,
        }
    }
    /// Add a page.
    #[must_use]
    pub fn item(mut self, item: impl Into<String>) -> Self {
        self.items.push(item.into());
        self
    }
    /// Add pages.
    #[must_use]
    pub fn items<S: Into<String>>(mut self, items: impl IntoIterator<Item = S>) -> Self {
        self.items.extend(items.into_iter().map(Into::into));
        self
    }
    /// The page shown first.
    #[must_use]
    pub fn selected(mut self, i: usize) -> Self {
        self.selected = i;
        self
    }
    /// Height of one page in px (default 200).
    #[must_use]
    pub fn height(mut self, px: f32) -> Self {
        self.height = px;
        self
    }
    /// Show the page dots (default on).
    #[must_use]
    pub fn dots(mut self, on: bool) -> Self {
        self.dots = on;
        self
    }
    /// Show chevron buttons that turn a page (default off).
    #[must_use]
    pub fn arrows(mut self, on: bool) -> Self {
        self.arrows = on;
        self
    }
    /// Turn a page by itself every `secs` seconds, back and forth, until the user turns one.
    #[must_use]
    pub fn autoplay(mut self, secs: f32) -> Self {
        self.autoplay = Some(secs);
        self
    }
    /// Pace and easing of the page change.
    #[must_use]
    pub fn motion(mut self, m: dodai_core::motion::Motion) -> Self {
        self.motion = Some(m);
        self
    }
    /// The bundle to spawn. Listen for `ControlKind::Select` when a page turns.
    pub fn bundle(self) -> impl Bundle {
        use crate::data::{SnapArrow, SnapChrome, SnapDot};
        use crate::kit::{kit, kit_pressable, Kit};
        use bevy::ecs::spawn::{SpawnRelated, SpawnWith};
        use bevy::prelude::{children, default, ChildOf, Children, JustifyContent, Node, Val};
        let len = self.items.len();
        let (items, dots, arrows, selected) = (self.items, self.dots, self.arrows, self.selected);
        let auto = self.autoplay;
        (
            crate::data::snap_stack(len),
            crate::data::UiSnapHeight(self.height),
            crate::pace::UiMotion(self.motion),
            crate::deferred::Deferred::new(move |e| {
                if let Some(mut s) = e.get_mut::<crate::data::UiSnapStack>() {
                    s.page = selected.min(len.saturating_sub(1));
                }
                if let Some(secs) = auto {
                    e.insert(crate::data::UiSnapAuto::every(secs));
                }
            }),
            Children::spawn(SpawnWith(
                move |c: &mut bevy::ecs::relationship::RelatedSpawner<ChildOf>| {
                    for label in items {
                        c.spawn((
                            kit(Kit::Card(dodai_core::CardVariant::Outlined)),
                            Node {
                                width: Val::Percent(100.0),
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            children![crate::widgets::text(
                                label,
                                crate::widgets::TextRole::Content
                            )],
                        ));
                    }
                    if arrows {
                        for d in [-1, 1] {
                            c.spawn((
                                SnapChrome,
                                SnapArrow(d),
                                kit_pressable(Kit::Chip { selected: false }),
                                children![crate::parts::glyph(
                                    if d < 0 {
                                        crate::parts::Glyph::ChevronUp
                                    } else {
                                        crate::parts::Glyph::ChevronDown
                                    },
                                    18
                                )],
                            ));
                        }
                    }
                    if dots {
                        for i in 0..len {
                            c.spawn((
                                SnapChrome,
                                SnapDot(i),
                                kit(Kit::Dot(None)),
                                Node {
                                    width: Val::Px(8.0),
                                    height: Val::Px(8.0),
                                    ..default()
                                },
                            ));
                        }
                    }
                },
            )),
        )
    }
}

/// A table with sorting.
pub struct DataTable {
    columns: Vec<crate::data::Column>,
    rows: Vec<Vec<String>>,
    filter: String,
    height: Option<f32>,
    selectable: bool,
    corners: Option<dodai_core::Corners>,
}

impl DataTable {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            columns: Vec::new(),
            rows: Vec::new(),
            filter: String::new(),
            height: None,
            selectable: false,
            corners: None,
        }
    }
    /// The columns.
    #[must_use]
    pub fn columns(mut self, columns: Vec<crate::data::Column>) -> Self {
        self.columns = columns;
        self
    }
    /// The rows of cells.
    #[must_use]
    pub fn rows(mut self, rows: Vec<Vec<String>>) -> Self {
        self.rows = rows;
        self
    }
    /// Take the rows from a shared buffer (cheap to hand over for big tables).
    #[must_use]
    pub fn rows_shared(mut self, rows: std::sync::Arc<Vec<Vec<String>>>) -> Self {
        self.rows = std::sync::Arc::try_unwrap(rows).unwrap_or_else(|a| (*a).clone());
        self
    }
    /// Cut (or round) only these corners instead of the design's.
    #[must_use]
    pub fn corners(mut self, c: dodai_core::Corners) -> Self {
        self.corners = Some(c);
        self
    }
    /// Show only rows containing this text.
    #[must_use]
    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = filter.into();
        self
    }
    /// Viewport height in px; the rows scroll inside it.
    #[must_use]
    pub fn height(mut self, px: f32) -> Self {
        self.height = Some(px);
        self
    }
    /// Add a checkbox column with select-all; the table sends `Change` and keeps the checked
    /// source rows in `UiDataTable::selected`.
    #[must_use]
    pub fn selectable(mut self, on: bool) -> Self {
        self.selectable = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let corners = self.corners;
        (
            crate::data::data_table_with(
                self.columns,
                self.rows,
                &self.filter,
                self.height,
                self.selectable,
            ),
            crate::deferred::Deferred::new(move |e| {
                if let Some(c) = corners {
                    e.insert(crate::surface::SurfaceShape {
                        corners: Some(c),
                        radii: None,
                    });
                }
            }),
        )
    }
}

/// A table.
pub struct Table {
    columns: Vec<crate::data::Column>,
    rows: Vec<Vec<String>>,
    weights: Vec<f32>,
    selected: Option<usize>,
    sorted: Option<(usize, bool)>,
}

impl Table {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            columns: Vec::new(),
            rows: Vec::new(),
            weights: Vec::new(),
            selected: None,
            sorted: None,
        }
    }
    /// The columns.
    #[must_use]
    pub fn columns(mut self, columns: Vec<crate::data::Column>) -> Self {
        self.columns = columns;
        self
    }
    /// The rows of cells.
    #[must_use]
    pub fn rows(mut self, rows: Vec<Vec<String>>) -> Self {
        self.rows = rows;
        self
    }
    /// Relative column widths.
    #[must_use]
    pub fn weights(mut self, weights: impl IntoIterator<Item = f32>) -> Self {
        self.weights = weights.into_iter().collect();
        self
    }
    /// Highlight this row.
    #[must_use]
    pub fn selected(mut self, row: usize) -> Self {
        self.selected = Some(row);
        self
    }
    /// Show a sort arrow on `column` (`ascending` points up).
    #[must_use]
    pub fn sorted(mut self, column: usize, ascending: bool) -> Self {
        self.sorted = Some((column, ascending));
        self
    }
    /// The bundle to spawn.
    pub fn bundle(mut self) -> impl Bundle {
        for (c, w) in self.columns.iter_mut().zip(&self.weights) {
            c.weight = w.max(0.1);
        }
        crate::data::table_with(self.columns, self.rows, self.selected, self.sorted)
    }
}

/// Pick a design system.
pub struct DesignSystemSelector {
    theme: crate::DodaiTheme,
    popup_surface: Option<dodai_core::Surface>,
}

impl DesignSystemSelector {
    /// A new one. Content: theme.
    pub fn new(theme: crate::DodaiTheme) -> Self {
        Self {
            theme,
            popup_surface: None,
        }
    }
    /// Frost and opacity of the chip row.
    #[must_use]
    pub fn popup_surface(mut self, s: dodai_core::Surface) -> Self {
        self.popup_surface = Some(s);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let surface = self.popup_surface;
        (
            crate::themes::design_system_selector(&self.theme),
            crate::deferred::Deferred::new(move |e| {
                if let Some(s) = surface {
                    e.insert(crate::glass::UiGlass::of(dodai_core::SurfaceClass::Panel).with(s));
                }
            }),
        )
    }
}

/// A track with a marker over the chosen label.
pub struct SelectionTrack {
    labels: Vec<String>,
    selected: usize,
    marker: crate::effects::SelectionMarker,
}

impl SelectionTrack {
    /// A new one. Content: labels.
    pub fn new(labels: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            labels: labels.into_iter().map(Into::into).collect(),
            selected: 0,
            marker: crate::effects::SelectionMarker::Fill,
        }
    }
    /// Index of the chosen label.
    #[must_use]
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }
    /// The marker drawn.
    #[must_use]
    pub fn marker(mut self, marker: crate::effects::SelectionMarker) -> Self {
        self.marker = marker;
        self
    }
    /// The row itself, for a track you fill yourself: it records where the row sits.
    pub fn container(&self) -> impl Bundle {
        crate::effects::selection_container(self.marker, self.selected)
    }
    /// Item `i` of such a row: the pointer's target.
    pub fn item(&self, i: usize) -> impl Bundle {
        crate::effects::selection_item(i)
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        {
            let o = self
                .labels
                .iter()
                .map(String::as_str)
                .collect::<Vec<&str>>();
            crate::effects::selection_track(&o, self.selected, self.marker)
        }
    }
}

/// Hides what is far outside the window, so a long page only draws what is near.
pub struct Lazy {
    margin: f32,
}

impl Lazy {
    /// A new one with a margin of 500 px. Content: none.
    pub fn new() -> Self {
        Self { margin: 500.0 }
    }
    /// Distance outside the window (px) within which the child is realised.
    #[must_use]
    pub fn margin(mut self, px: f32) -> Self {
        self.margin = px;
        self
    }
    /// The component to add to the node.
    pub fn bundle(self) -> impl Bundle {
        crate::effects::UiLazy {
            margin: self.margin,
        }
    }
}

impl Default for Lazy {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builders_form::*;
    use crate::builders_items::*;
    use crate::builders_menu::*;
    use crate::builders_misc::*;
    use crate::builders_nav::*;

    #[test]
    fn every_builder_makes_a_bundle() {
        fn is_bundle(_: impl Bundle) {}
        is_bundle(AxisGizmo::new(1.0).bundle());
        is_bundle(BottomAppBar::new().bundle());
        is_bundle(BottomSheet::new().bundle());
        is_bundle(SideSheet::new("x").bundle());
        is_bundle(Carousel::new().bundle());
        is_bundle(Clock::new().bundle());
        is_bundle(CodeBlock::new("x").bundle());
        is_bundle(ColorPicker::new(vec![bevy::prelude::Color::WHITE]).bundle());
        is_bundle(Combobox::new().options(["a", "b"]).bundle());
        is_bundle(Command::new("a").hint("b").bundle());
        is_bundle(CommandPalette::new().commands(["a", "b"]).bundle());
        is_bundle(ContextMenu::new().bundle());
        is_bundle(Menu::new().bundle());
        is_bundle(DropdownMenu::new("x").bundle());
        is_bundle(SplitButton::new("x").bundle());
        is_bundle(FabMenu::new().bundle());
        is_bundle(Fab::new("+").bundle());
        is_bundle(CountUp::new(1.0).bundle());
        is_bundle(DateInput::new().bundle());
        is_bundle(TimeInput::new().bundle());
        is_bundle(DatePicker::new(2026, 1).bundle());
        is_bundle(DateTimeRangePicker::new(2026, 1).bundle());
        is_bundle(TimePicker::new(1, 1).bundle());
        is_bundle(DateTimePicker::new(2026, 1).bundle());
        is_bundle(Stopwatch::new().bundle());
        is_bundle(Timer::new().bundle());
        is_bundle(TapTempo::new().bundle());
        is_bundle(FileDropZone::new().bundle());
        is_bundle(FormField::new("x").bundle());
        is_bundle(FrostedScene::new(1.0, 1.0).bundle());
        is_bundle(FullScreenDialog::new("x").bundle());
        is_bundle(HoverCard::new().bundle());
        is_bundle(IconBadge::new(dodai_icons::IconId::Check, "x").bundle());
        is_bundle(IconButton::new(dodai_icons::IconId::Check).bundle());
        let _ = LoadingIndicator::new().contained(true);
        is_bundle(InputBox::new().bundle());
        is_bundle(Kbd::new("x").bundle());
        is_bundle(Knob::new(1.0).bundle());
        is_bundle(NumberStepper::new(1.0).bundle());
        is_bundle(OtpInput::new(3).bundle());
        is_bundle(TagField::new(["a", "b"]).bundle());
        is_bundle(NavigationBar::new().bundle());
        is_bundle(NavigationRail::new().bundle());
        is_bundle(NavigationDrawer::new().bundle());
        is_bundle(ModalDrawer::new().bundle());
        is_bundle(NavigationItem::new("x").bundle());
        is_bundle(TopAppBar::new("x").bundle());
        is_bundle(SearchBar::new().bundle());
        is_bundle(SearchView::new().bundle());
        is_bundle(ResponsiveShell::new().bundle());
        is_bundle(TreeView::new(vec![]).bundle());
        is_bundle(TreeNavigation::new(vec![]).bundle());
        is_bundle(Popover::new().bundle());
        is_bundle(RichTooltip::new("x", "x").bundle());
        is_bundle(DodaiTooltip::new("x").bundle());
        is_bundle(Toolbar::new().bundle());
        is_bundle(ScrollSpy::new(["a", "b"]).bundle());
        is_bundle(SnapStack::new().items(["a", "b"]).bundle());
        is_bundle(SplitPane::new().bundle());
        is_bundle(PageGrid::new().bundle());
        is_bundle(DataTable::new().bundle());
        is_bundle(Table::new().bundle());
        is_bundle(List::new().bundle());
        is_bundle(ThemeSelector::new(crate::DodaiTheme::default()).bundle());
        is_bundle(DesignSystemSelector::new(crate::DodaiTheme::default()).bundle());
        is_bundle(SelectOption::new("x").bundle());
        is_bundle(Image::new().bundle());
        is_bundle(DialogCard::new("x").bundle());
        is_bundle(SelectionTrack::new(["a", "b"]).bundle());
    }
}

#[cfg(test)]
mod behaviour_tests {
    use super::*;
    use crate::testing::component_app;
    use bevy::prelude::*;

    fn run(app: &mut App) {
        for _ in 0..3 {
            app.update();
        }
    }

    fn item_nodes(app: &mut App, root: Entity) -> Vec<Node> {
        let mut found = Vec::new();
        let mut q = app
            .world_mut()
            .query_filtered::<&Children, With<crate::data::CarouselStrip>>();
        let strips: Vec<Vec<Entity>> = q.iter(app.world()).map(|c| c.iter().collect()).collect();
        let _ = root;
        for items in strips {
            for i in items {
                found.push(app.world().get::<Node>(i).unwrap().clone());
            }
        }
        found
    }

    #[test]
    fn a_carousel_starts_at_the_selected_item_and_shows_only_visible_ones() {
        let mut app = component_app();
        let id = app
            .world_mut()
            .spawn(
                Carousel::new()
                    .item("a")
                    .item("b")
                    .item("c")
                    .item("d")
                    .visible(2)
                    .selected(1)
                    .bundle(),
            )
            .id();
        run(&mut app);
        assert_eq!(
            app.world()
                .get::<crate::data::UiCarousel>(id)
                .unwrap()
                .start,
            1
        );
        let shown: Vec<bool> = item_nodes(&mut app, id)
            .iter()
            .map(|n| n.display != Display::None)
            .collect();
        assert_eq!(shown, [false, true, true, false]);
    }

    #[test]
    fn selected_past_the_end_is_clamped_so_the_row_stays_full() {
        let mut app = component_app();
        let id = app
            .world_mut()
            .spawn(
                Carousel::new()
                    .item("a")
                    .item("b")
                    .item("c")
                    .visible(2)
                    .selected(9)
                    .bundle(),
            )
            .id();
        run(&mut app);
        assert_eq!(
            app.world()
                .get::<crate::data::UiCarousel>(id)
                .unwrap()
                .start,
            1
        );
    }

    #[test]
    fn a_fixed_item_width_applies_unless_fill_is_set() {
        let mut app = component_app();
        let id = app
            .world_mut()
            .spawn(
                Carousel::new()
                    .item("a")
                    .item("b")
                    .item_width(120.0)
                    .bundle(),
            )
            .id();
        run(&mut app);
        let n = item_nodes(&mut app, id);
        assert_eq!(n[0].flex_basis, Val::Px(120.0));
        assert_eq!(n[0].flex_grow, 0.0);
        let mut app = component_app();
        let id = app
            .world_mut()
            .spawn(
                Carousel::new()
                    .item("a")
                    .item("b")
                    .item_width(120.0)
                    .fill(true)
                    .bundle(),
            )
            .id();
        run(&mut app);
        let n = item_nodes(&mut app, id);
        assert_eq!(n[0].flex_grow, 1.0);
    }

    #[test]
    fn a_clock_takes_its_face_seconds_and_offset_from_the_builder() {
        let mut app = component_app();
        let id = app
            .world_mut()
            .spawn(
                Clock::new()
                    .face(dodai_core::clock_math::ClockFace::Digital)
                    .seconds(false)
                    .digital(false)
                    .utc_offset_minutes(90)
                    .bundle(),
            )
            .id();
        run(&mut app);
        let c = app.world().get::<crate::time::UiClock>(id).unwrap();
        assert_eq!(c.face, dodai_core::clock_math::ClockFace::Digital);
        assert!(!c.seconds && !c.digital);
        assert_eq!(c.offset_min, Some(90));
    }

    #[test]
    fn a_clock_at_utc_has_no_offset() {
        let mut app = component_app();
        let id = app.world_mut().spawn(Clock::new().bundle()).id();
        run(&mut app);
        assert_eq!(
            app.world()
                .get::<crate::time::UiClock>(id)
                .unwrap()
                .offset_min,
            None
        );
    }
}

#[cfg(test)]
mod gap_tests {
    use super::*;
    use bevy::prelude::*;

    #[test]
    fn a_scroll_spy_follows_the_scroll_unless_pinned() {
        let mut s = ScrollSpy::new(["a", "b", "c"]);
        let tops = [0.0, 100.0, 220.0];
        assert_eq!(s.current(&tops, 0.0, 10.0), Some(0));
        assert_eq!(
            s.current(&tops, 95.0, 10.0),
            Some(1),
            "slack pulls the next one in"
        );
        assert_eq!(s.current(&tops, 500.0, 10.0), Some(2));
        s.pin("a");
        assert_eq!(s.current(&tops, 500.0, 10.0), Some(0), "pinned wins");
        s.release();
        assert_eq!(s.current(&tops, 500.0, 10.0), Some(2));
        assert_eq!(s.current(&[], 0.0, 0.0), None);
    }

    #[test]
    fn live_pushes_on_the_interval_and_reports_how_far_it_has_slid() {
        let mut l = crate::data::Live::new(8);
        let mut n = 0;
        assert_eq!(
            l.advance(0.5, 1.0, |i| {
                n += 1;
                i as f32
            }),
            1,
            "first call samples once"
        );
        assert_eq!(l.advance(0.5, 1.2, |_| 9.0), 0, "not due yet");
        assert_eq!(l.advance(0.5, 1.6, |_| 9.0), 1);
        assert_eq!(
            l.advance(0.5, 20.0, |_| 7.0),
            1,
            "a stall resumes from now, not from the past"
        );
        assert_eq!(l.advance(0.5, 20.6, |_| 7.0), 1);
        assert!(l.values().len() >= 4);
        let s = l.scroll(20.7);
        assert!(s > 0.0 && s <= 1.0);
        assert_eq!(n, 1);
    }

    #[test]
    fn a_frosted_scene_spawns_its_panels_and_a_tooltip_changes_text() {
        let mut app = crate::testing::component_app();
        app.add_plugins(bevy::asset::AssetPlugin::default());
        app.init_asset::<bevy::prelude::Image>();
        let id = app
            .world_mut()
            .spawn(
                FrostedScene::mesh("m", 120.0, 80.0)
                    .radius(6.0)
                    .panel(10.0, 10.0, 50.0, 30.0, "hi")
                    .bundle(),
            )
            .id();
        app.update();
        app.update();
        let w = app.world();
        assert_eq!(w.entity(id).get::<Children>().map_or(0, |c| c.len()), 1);
        assert!(
            w.entity(id).get::<ImageNode>().is_some(),
            "the generated picture"
        );
        let a = DodaiTooltip::new("a").text("b");
        assert_eq!(a.text, "b");
    }

    #[test]
    fn selection_pieces_and_markers_have_their_constructors() {
        use crate::effects::SelectionMarker;
        assert_eq!(SelectionMarker::fill(), SelectionMarker::Fill);
        assert_eq!(SelectionMarker::underline(), SelectionMarker::Underline);
        let t = SelectionTrack::new(["a", "b"]).selected(1);
        let mut app = crate::testing::component_app();
        let row = app.world_mut().spawn(t.container()).id();
        let item = app.world_mut().spawn(t.item(1)).id();
        app.update();
        assert!(app
            .world()
            .entity(row)
            .get::<crate::interact::UiSelectGroup>()
            .is_some());
        assert!(app
            .world()
            .entity(item)
            .get::<crate::interact::UiSelectable>()
            .is_some());
    }
}
