//! Builders for layout, media and display components with their spec properties (see
//! `docs/NAMING.md`).

use bevy::prelude::*;
use dodai_core::ImageFit;
use dodai_icons::IconId;

use crate::deferred::Later;
use crate::widgets::{self, text, TextRole};

type Part = Box<dyn FnOnce(&mut Later) + Send + Sync>;

// ------------------------------------------------------------------ layout

/// Two panes with a draggable divider.
pub struct SplitPane {
    ratio: f32,
    height: Option<f32>,
    first: Option<Part>,
    second: Option<Part>,
}

impl SplitPane {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            ratio: 0.5,
            height: None,
            first: None,
            second: None,
        }
    }
    /// Share of the first pane (0..1).
    #[must_use]
    pub fn ratio(mut self, ratio: f32) -> Self {
        self.ratio = ratio;
        self
    }
    /// Height in px.
    #[must_use]
    pub fn height(mut self, px: f32) -> Self {
        self.height = Some(px);
        self
    }
    /// The first pane.
    #[must_use]
    pub fn first(mut self, pane: impl Bundle) -> Self {
        self.first = Some(Box::new(move |l: &mut Later| l.child(pane)));
        self
    }
    /// The second pane.
    #[must_use]
    pub fn second(mut self, pane: impl Bundle) -> Self {
        self.second = Some(Box::new(move |l: &mut Later| l.child(pane)));
        self
    }
    /// The bundle to spawn: first pane, handle, second pane.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        if let Some(f) = self.first {
            f(&mut later);
        }
        later.child(crate::data::split_handle());
        if let Some(s) = self.second {
            s(&mut later);
        }
        if let Some(h) = self.height {
            later.node(move |n| n.height = Val::Px(h));
        }
        (crate::data::split_pane(self.ratio), later.into_deferred())
    }
}

impl Default for SplitPane {
    fn default() -> Self {
        Self::new()
    }
}

/// A wrapping grid of the design's columns.
pub struct PageGrid {
    width: Option<f32>,
    cells: Vec<Part>,
}

impl PageGrid {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            width: None,
            cells: Vec::new(),
        }
    }
    /// The width the grid lays out in, instead of the window's.
    #[must_use]
    pub fn width(mut self, px: f32) -> Self {
        self.width = Some(px);
        self
    }
    /// A cell spanning `span` columns.
    #[must_use]
    pub fn cell(mut self, span: u32, content: impl Bundle) -> Self {
        self.cells.push(Box::new(move |l: &mut Later| {
            l.child((crate::data::UiGridSpan(span.max(1)), content));
        }));
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        for c in self.cells {
            c(&mut later);
        }
        let width = self.width;
        later.then(move |e| {
            if let Some(mut g) = e.get_mut::<crate::data::UiPageGrid>() {
                g.width = width;
            }
        });
        (crate::data::page_grid(), later.into_deferred())
    }
}

impl Default for PageGrid {
    fn default() -> Self {
        Self::new()
    }
}

// ------------------------------------------------------------------ image

/// A picture with an optional caption.
pub struct Image {
    width: f32,
    height: f32,
    source: Option<Handle<bevy::prelude::Image>>,
    path: Option<String>,
    fit: ImageFit,
    caption: Option<String>,
    caption_on_image: bool,
    video: bool,
}

impl Image {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            width: 100.0,
            height: 100.0,
            source: None,
            path: None,
            fit: ImageFit::Cover,
            caption: None,
            caption_on_image: false,
            video: false,
        }
    }
    /// Loads the picture from a URL (an asset path; web sources need the app's asset plugin).
    #[must_use]
    pub fn url(mut self, u: impl Into<String>) -> Self {
        self.path = Some(u.into());
        self
    }
    /// Width and height in px.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }
    /// Width in px.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
    /// Height in px.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
    /// An already loaded picture.
    #[must_use]
    pub fn source(mut self, source: Handle<bevy::prelude::Image>) -> Self {
        self.source = Some(source);
        self
    }
    /// Load the picture from an asset path.
    #[must_use]
    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }
    /// How the picture fills its box.
    #[must_use]
    pub fn fit(mut self, fit: ImageFit) -> Self {
        self.fit = fit;
        self
    }
    /// Caption text.
    #[must_use]
    pub fn caption(mut self, c: impl Into<String>) -> Self {
        self.caption = Some(c.into());
        self
    }
    /// Lay the caption over the picture on a dark fade instead of below it.
    #[must_use]
    pub fn caption_on_image(mut self, on: bool) -> Self {
        self.caption_on_image = on;
        self
    }
    /// Overlay a play badge (a video poster).
    #[must_use]
    pub fn video(mut self, on: bool) -> Self {
        self.video = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        let (w, h, fit, path) = (self.width, self.height, self.fit, self.path);
        later.then(move |e| {
            if let Some(path) = path {
                let handle: Handle<bevy::prelude::Image> =
                    e.world().resource::<AssetServer>().load(path);
                if let Some(mut i) = e.get_mut::<ImageNode>() {
                    i.image = handle;
                }
            }
            if let Some(mut i) = e.get_mut::<ImageNode>() {
                i.image_mode = match fit {
                    ImageFit::Fill => NodeImageMode::Stretch,
                    ImageFit::Cover | ImageFit::Contain => NodeImageMode::Auto,
                };
            }
            if let Some(mut n) = e.get_mut::<Node>() {
                n.width = Val::Px(w);
                n.height = Val::Px(h);
                n.overflow = Overflow::clip();
                n.align_items = AlignItems::Center;
                n.justify_content = JustifyContent::Center;
            }
        });
        if self.video {
            later.child((
                widgets::icon(IconId::Check, 28),
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
            ));
        }
        if let Some(c) = self.caption {
            let over = self.caption_on_image;
            later.child((
                text(c, TextRole::Caption),
                Node {
                    position_type: if over {
                        PositionType::Absolute
                    } else {
                        PositionType::Relative
                    },
                    bottom: if over { Val::Px(0.0) } else { Val::Auto },
                    padding: UiRect::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(if over {
                    Color::srgba(0.0, 0.0, 0.0, 0.55)
                } else {
                    Color::NONE
                }),
            ));
        }
        (
            crate::data::image(self.source, self.width, self.height),
            later.into_deferred(),
        )
    }
}

impl Default for Image {
    fn default() -> Self {
        Self::new()
    }
}

// ------------------------------------------------------------------ small display

/// A row of a select list.
pub struct SelectOption {
    label: String,
    selected: bool,
    index: usize,
    swatches: Vec<Color>,
}

impl SelectOption {
    /// A new one. Content: label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            selected: false,
            index: 0,
            swatches: Vec::new(),
        }
    }
    /// The chosen option.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    /// Position in its list.
    #[must_use]
    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
    /// Colour swatches shown beside the label.
    #[must_use]
    pub fn swatches(mut self, colors: impl IntoIterator<Item = Color>) -> Self {
        self.swatches = colors.into_iter().collect();
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        for c in self.swatches {
            later.child((
                Node {
                    width: Val::Px(12.0),
                    height: Val::Px(12.0),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    margin: UiRect::left(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(c),
            ));
        }
        (
            crate::overlay::select_option(self.label, self.selected, self.index),
            later.into_deferred(),
        )
    }
}

/// Monospace source text.
pub struct CodeBlock {
    code: String,
    line_numbers: bool,
    max_height: Option<f32>,
    language: Option<String>,
    copy_button: bool,
    scrollbar: bool,
}

impl CodeBlock {
    /// A new one. Content: code.
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            line_numbers: false,
            max_height: None,
            language: None,
            copy_button: false,
            scrollbar: false,
        }
    }
    /// Show a copy button; the button carries the text in `UiCopyText` and the app copies it.
    #[must_use]
    pub fn copy_button(mut self, on: bool) -> Self {
        self.copy_button = on;
        self
    }
    /// Draw scrollbars (off by default; wheel and trackpad scrolling always work).
    #[must_use]
    pub fn scrollbar(mut self, on: bool) -> Self {
        self.scrollbar = on;
        self
    }
    /// Highlight the code as this language (`rust`, `js`, `json`, ...).
    #[must_use]
    pub fn language(mut self, l: impl Into<String>) -> Self {
        self.language = Some(l.into());
        self
    }
    /// A column of line numbers before the code.
    #[must_use]
    pub fn line_numbers(mut self, on: bool) -> Self {
        self.line_numbers = on;
        self
    }
    /// Scroll vertically past `px` instead of growing with the code.
    #[must_use]
    pub fn max_height(mut self, px: f32) -> Self {
        self.max_height = Some(px);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let n = self.code.lines().count().max(1);
        let w = n.to_string().len();
        let numbered = self.line_numbers;
        let prefix = move |i: usize| {
            if numbered {
                format!("{:>w$}  ", i + 1)
            } else {
                String::new()
            }
        };
        let lang = self.language.clone();
        let code = if self.line_numbers && lang.is_none() {
            self.code
                .lines()
                .enumerate()
                .map(|(i, l)| format!("{}{l}", prefix(i)))
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            self.code.clone()
        };
        let mut later = Later::default();
        if let Some(lang) = lang {
            // Coloured spans: the plain text of the block is empty and the spans carry it.
            let lines = dodai_core::syntax::highlight_lines(&self.code, &lang);
            let source = self.code.clone();
            later.then(move |e| {
                let kids: Vec<Entity> = e
                    .get::<Children>()
                    .map(|c| c.iter().collect())
                    .unwrap_or_default();
                let Some(root) = kids.first().copied() else {
                    return;
                };
                e.world_scope(|w| {
                    if let Some(mut t) = w.get_mut::<widgets::UiText>(root) {
                        t.raw = String::new();
                    }
                    let text_lines: Vec<&str> = source.split('\n').collect();
                    for (i, line) in text_lines.iter().enumerate() {
                        let mut spans: Vec<(String, Option<dodai_core::syntax::CodeToken>)> =
                            Vec::new();
                        if numbered {
                            spans.push((prefix(i), Some(dodai_core::syntax::CodeToken::Comment)));
                        }
                        let mut at = 0;
                        for (r, tok) in lines.get(i).into_iter().flatten() {
                            if r.start > at {
                                spans.push((line[at..r.start].to_string(), None));
                            }
                            spans.push((line[r.clone()].to_string(), Some(*tok)));
                            at = r.end;
                        }
                        if at < line.len() {
                            spans.push((line[at..].to_string(), None));
                        }
                        if i + 1 < text_lines.len() {
                            spans.push(("\n".to_string(), None));
                        }
                        for (txt, tok) in spans {
                            let span = w
                                .spawn((
                                    TextSpan::new(txt),
                                    TextColor(Color::WHITE),
                                    UiCodeSpan(tok),
                                ))
                                .id();
                            w.entity_mut(root).add_child(span);
                        }
                    }
                });
            });
        }
        let bar = self.scrollbar;
        let copy = self.copy_button.then(|| self.code.clone());
        if let Some(text) = copy {
            later.then(move |e| {
                let me = e.id();
                e.world_scope(|w| {
                    let b = w
                        .spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                top: Val::Px(4.0),
                                right: Val::Px(4.0),
                                ..default()
                            },
                            UiCopyText(text),
                            widgets::ControlPointer::default(),
                            children![widgets::text("Copy", TextRole::Control)],
                        ))
                        .id();
                    w.entity_mut(me).add_child(b);
                });
            });
        }
        if let Some(h) = self.max_height {
            later.node(move |n| {
                n.max_height = Val::Px(h);
                n.overflow = Overflow::scroll_y();
                if !bar {
                    n.scrollbar_width = 0.0;
                }
            });
            later.then(|e| {
                e.insert(crate::data::UiScrollArea);
            });
        }
        (crate::components::code_block(code), later.into_deferred())
    }
}

/// A coloured stretch of a highlighted code block; `None` is plain code.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiCodeSpan(pub Option<dodai_core::syntax::CodeToken>);

/// The text a code block's copy button puts on the clipboard (the app does the copying).
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct UiCopyText(pub String);

/// Colours the spans of highlighted code blocks from the theme.
pub(crate) fn style_code_spans(
    theme: Res<crate::theme::DodaiTheme>,
    mut spans: Query<(&UiCodeSpan, &mut TextColor)>,
) {
    use dodai_core::syntax::CodeToken as T;
    let p = &theme.palette;
    for (s, mut c) in &mut spans {
        let want = crate::theme::color(match s.0 {
            None => p.text,
            Some(T::Keyword) => p.primary,
            Some(T::Str) => p.success,
            Some(T::Comment) => p.text_muted,
            Some(T::Number) => p.warning,
            Some(T::Type) => p.info,
        });
        if c.0 != want {
            c.0 = want;
        }
    }
}

/// An icon with a count or a dot.
pub fn count_text(n: u32) -> String {
    if n > 99 {
        "99+".into()
    } else {
        n.to_string()
    }
}

// ------------------------------------------------------------------ search view

/// A search bar with its results below.
pub struct SearchView {
    items: Vec<String>,
    placeholder: String,
    open: bool,
    full_screen: bool,
    recent: usize,
    max_rows: Option<usize>,
    clear: bool,
}

impl SearchView {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            placeholder: String::new(),
            open: true,
            full_screen: false,
            recent: 0,
            max_rows: None,
            clear: false,
        }
    }
    /// The results.
    #[must_use]
    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }
    /// Dimmed hint shown while empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
    /// Whether the results are shown (default shown).
    #[must_use]
    pub fn open(mut self, on: bool) -> Self {
        self.open = on;
        self
    }
    /// Docked (drops down) or full-screen (fills the parent).
    #[must_use]
    pub fn mode(mut self, mode: dodai_core::SearchMode) -> Self {
        self.full_screen = mode == dodai_core::SearchMode::FullScreen;
        self
    }
    /// The first `n` results are recent searches and get the history icon.
    #[must_use]
    pub fn recent(mut self, n: usize) -> Self {
        self.recent = n;
        self
    }
    /// Most rows shown before scrolling.
    #[must_use]
    pub fn max_rows(mut self, n: usize) -> Self {
        self.max_rows = Some(n);
        self
    }
    /// Show a cross button that empties the field.
    #[must_use]
    pub fn clear(mut self, on: bool) -> Self {
        self.clear = on;
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let o: Vec<&str> = self.items.iter().map(String::as_str).collect();
        let (open, full, recent, max_rows, clear) = (
            self.open,
            self.full_screen,
            self.recent,
            self.max_rows,
            self.clear,
        );
        (
            crate::nav::search_view(self.placeholder, &o),
            crate::deferred::Deferred::new(move |e| {
                if full {
                    if let Some(mut n) = e.get_mut::<Node>() {
                        n.position_type = PositionType::Absolute;
                        n.left = Val::Px(0.0);
                        n.top = Val::Px(0.0);
                        n.width = Val::Percent(100.0);
                        n.height = Val::Percent(100.0);
                    }
                }
                let kids: Vec<Entity> = e
                    .get::<Children>()
                    .map(|c| c.iter().collect())
                    .unwrap_or_default();
                e.world_scope(|w| {
                    let (bar, list) = (kids.first().copied(), kids.get(1).copied());
                    if let (Some(list), false) = (list, open) {
                        if let Some(mut n) = w.get_mut::<Node>(list) {
                            n.display = Display::None;
                        }
                    }
                    if let (Some(list), Some(rows)) = (list, max_rows) {
                        if let Some(mut n) = w.get_mut::<Node>(list) {
                            n.max_height = Val::Px(36.0 * rows as f32);
                            n.overflow = Overflow::scroll_y();
                        }
                        w.entity_mut(list).insert(crate::data::UiScrollArea);
                    }
                    if let Some(list) = list {
                        let rows: Vec<Entity> = w
                            .get::<Children>(list)
                            .map(|c| c.iter().collect())
                            .unwrap_or_default();
                        for r in rows.into_iter().take(recent) {
                            let icon = w.spawn(widgets::icon_sm(IconId::Search)).id();
                            w.entity_mut(r).insert_children(0, &[icon]);
                        }
                    }
                    if let (Some(bar), true) = (bar, clear) {
                        let field = w.get::<Children>(bar).and_then(|c| {
                            c.iter()
                                .find(|k| w.get::<widgets::UiTextInput>(*k).is_some())
                        });
                        if let Some(field) = field {
                            let x = w
                                .spawn((
                                    crate::form::icon_button(
                                        IconId::Close,
                                        dodai_core::ButtonVariant::Ghost,
                                    ),
                                    UiClearField(field),
                                ))
                                .id();
                            w.entity_mut(bar).add_child(x);
                        }
                    }
                });
            }),
        )
    }
}

impl Default for SearchView {
    fn default() -> Self {
        Self::new()
    }
}

/// A button that empties a text field.
#[derive(Component, Debug, Clone, Copy)]
pub struct UiClearField(pub Entity);

/// Empties the field of every pressed clear button, and shows the button only while the field
/// has text.
pub(crate) fn clear_fields(
    mut messages: ResMut<Messages<widgets::ControlEvent>>,
    mut cursor: Local<bevy::ecs::message::MessageCursor<widgets::ControlEvent>>,
    buttons: Query<(Entity, &UiClearField)>,
    mut inputs: Query<&mut widgets::UiTextInput>,
    mut nodes: Query<&mut Node>,
) {
    let cleared: Vec<Entity> = cursor
        .read(&messages)
        .filter(|e| e.kind == widgets::ControlKind::Click)
        .filter_map(|e| buttons.get(e.entity).ok().map(|(_, c)| c.0))
        .collect();
    for field in cleared {
        if let Ok(mut i) = inputs.get_mut(field) {
            i.value.clear();
            messages.write(widgets::ControlEvent {
                entity: field,
                kind: widgets::ControlKind::ChangeText,
            });
        }
    }
    for (b, c) in &buttons {
        let show = inputs.get(c.0).is_ok_and(|i| !i.value.is_empty());
        if let Ok(mut n) = nodes.get_mut(b) {
            let d = if show { Display::Flex } else { Display::None };
            if n.display != d {
                n.display = d;
            }
        }
    }
}

// ------------------------------------------------------------------ dialog surface

/// A modal dialog.
pub struct Dialog {
    title: String,
    surface: Option<dodai_core::Surface>,
}

impl Dialog {
    /// A dialog titled `title`.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            surface: None,
        }
    }
    /// Texture and effects of the dialog box (frost, opacity).
    #[must_use]
    pub fn surface(mut self, s: dodai_core::Surface) -> Self {
        self.surface = Some(s);
        self
    }
    /// The bundle to spawn. Escape sends `ControlKind::Dismiss` and closes it.
    pub fn bundle(self) -> impl Bundle {
        let surface = self.surface;
        (
            crate::components::dialog(self.title),
            crate::disabled::UiDismiss,
            crate::deferred::Deferred::new(move |e| {
                if let Some(over) = surface {
                    e.insert(crate::glass::UiGlass {
                        class: Some(dodai_core::SurfaceClass::Panel),
                        over,
                        floating: true,
                    });
                }
            }),
        )
    }
}

/// Floating action button look: which button variant's colours it takes.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiFabVariant(pub dodai_core::ButtonVariant);

/// Paints floating action buttons that asked for a variant with that variant's colours.
pub(crate) fn style_fab_variants(
    theme: Res<crate::theme::DodaiTheme>,
    mut q: Query<(
        &UiFabVariant,
        &mut crate::surface::Surface,
        &mut widgets::Foreground,
    )>,
) {
    for (v, mut s, mut fg) in &mut q {
        let t = theme.button(v.0, dodai_core::ControlState::default());
        if s.fill != t.background {
            s.fill = t.background;
        }
        if fg.0 != t.foreground {
            fg.0 = t.foreground;
        }
    }
}

// ------------------------------------------------------------------ icon

/// A vector icon.
pub struct Icon {
    icon: IconId,
    size: u32,
    color: Option<dodai_core::Color>,
    state: Option<dodai_core::SymbolState>,
    filled: bool,
    modifier: Option<dodai_icons::Modifier>,
    weight: Option<f32>,
    pack: Option<dodai_icons::Pack>,
}

impl Icon {
    /// A new one. Content: the icon.
    pub fn new(icon: IconId) -> Self {
        Self {
            icon,
            size: 24,
            color: None,
            state: None,
            filled: false,
            modifier: None,
            weight: None,
            pack: None,
        }
    }
    /// Stroke width in px at 24 px size (scales with `size`; stroked drawings only).
    #[must_use]
    pub fn weight(mut self, w: f32) -> Self {
        self.weight = Some(w);
        self
    }
    /// Forces an icon pack instead of following the theme.
    #[must_use]
    pub fn pack(mut self, pack: dodai_icons::Pack) -> Self {
        self.pack = Some(pack);
        self
    }
    /// Size in px.
    #[must_use]
    pub fn size(mut self, px: u32) -> Self {
        self.size = px;
        self
    }
    /// Colour (default: the text colour).
    #[must_use]
    pub fn color(mut self, c: dodai_core::Color) -> Self {
        self.color = Some(c);
        self
    }
    /// What the symbol reports, as a theme colour (an explicit colour wins).
    #[must_use]
    pub fn state(mut self, s: dodai_core::SymbolState) -> Self {
        self.state = Some(s);
        self
    }
    /// The filled form where the pack has one.
    #[must_use]
    pub fn filled(mut self, on: bool) -> Self {
        self.filled = on;
        self
    }
    /// A derived variant of a hand-drawn Cyberpunk icon.
    #[must_use]
    pub fn modifier(mut self, m: dodai_icons::Modifier) -> Self {
        self.modifier = Some(m);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let (filled, modifier, color, state) = (self.filled, self.modifier, self.color, self.state);
        let (weight, pack) = (self.weight, self.pack);
        (
            widgets::icon(self.icon, self.size),
            crate::deferred::Deferred::new(move |e| {
                if let Some(mut i) = e.get_mut::<widgets::UiIcon>() {
                    i.filled = filled;
                    i.modifier = modifier;
                    i.weight = weight;
                    i.pack = pack;
                }
                if let Some(c) = color {
                    e.insert(widgets::Foreground(c));
                } else if let Some(s) = state {
                    let p = e
                        .world()
                        .resource::<crate::theme::DodaiTheme>()
                        .palette
                        .clone();
                    e.insert(widgets::Foreground(s.color(&p)));
                }
            }),
        )
    }
}

// ------------------------------------------------------------------ entry scope

/// A node whose children enter with an effect.
pub struct EntryScope {
    set: dodai_core::motion::EntrySet,
    key: u64,
    delay: f32,
}

impl EntryScope {
    /// A new one. Content: the effect.
    pub fn new(kind: impl Into<dodai_core::motion::EntrySet>) -> Self {
        Self {
            set: kind.into(),
            key: 0,
            delay: 0.0,
        }
    }
    /// Changing the key makes the children enter again.
    #[must_use]
    pub fn key(mut self, key: u64) -> Self {
        self.key = key;
        self
    }
    /// Start entering after this many seconds (stagger).
    #[must_use]
    pub fn delay(mut self, secs: f32) -> Self {
        self.delay = secs;
        self
    }
    /// The bundle to spawn; add the children.
    pub fn bundle(self) -> impl Bundle {
        (
            crate::effects::entry_scope(self.set),
            crate::effects::UiScopeKey(self.key),
            crate::effects::UiEntryDelay(self.delay),
        )
    }
}

// ------------------------------------------------------------------ scroll area

/// A box that scrolls its content.
pub struct ScrollArea {
    height: f32,
    max_height: Option<f32>,
    horizontal: bool,
    scrollbar: bool,
}

impl ScrollArea {
    /// A scroll area 240 px tall.
    pub fn new() -> Self {
        Self {
            height: 240.0,
            max_height: None,
            horizontal: false,
            scrollbar: true,
        }
    }
    /// Viewport height in px.
    #[must_use]
    pub fn height(mut self, px: f32) -> Self {
        self.height = px;
        self
    }
    /// Grow with the content up to `px`, then scroll.
    #[must_use]
    pub fn max_height(mut self, px: f32) -> Self {
        self.max_height = Some(px);
        self
    }
    /// Also scroll sideways when the content is wider than the viewport.
    #[must_use]
    pub fn horizontal(mut self, on: bool) -> Self {
        self.horizontal = on;
        self
    }
    /// Draw the scrollbars (default on). Off keeps wheel and trackpad scrolling.
    #[must_use]
    pub fn scrollbar(mut self, on: bool) -> Self {
        self.scrollbar = on;
        self
    }
    /// Spawn it.
    pub fn spawn<'a>(self, commands: &'a mut Commands) -> bevy::ecs::system::EntityCommands<'a> {
        let mut e = commands.spawn(crate::data::scroll_area(self.height));
        let (max, horizontal, bar) = (self.max_height, self.horizontal, self.scrollbar);
        e.queue(move |mut w: EntityWorldMut| {
            if let Some(mut n) = w.get_mut::<Node>() {
                if !bar {
                    n.scrollbar_width = 0.0;
                }
                if let Some(m) = max {
                    n.max_height = Val::Px(m);
                }
                n.overflow = if horizontal {
                    Overflow::scroll()
                } else {
                    Overflow::scroll_y()
                };
            }
        });
        e
    }
}

impl Default for ScrollArea {
    fn default() -> Self {
        Self::new()
    }
}

// ------------------------------------------------------------------ responsive shell

/// A sidebar beside the content that collapses on a narrow window.
pub struct ResponsiveShell {
    breakpoint: f32,
    sidebar: Option<Part>,
    content: Option<Part>,
    rail: Option<Part>,
    sidebar_width: Option<f32>,
    rail_width: f32,
    collapsed: bool,
    menu_label: String,
    collapse: bool,
}

impl ResponsiveShell {
    /// A new one. Content: none.
    pub fn new() -> Self {
        Self {
            breakpoint: 720.0,
            sidebar: None,
            content: None,
            rail: None,
            sidebar_width: None,
            rail_width: 64.0,
            collapsed: false,
            menu_label: "Menu".into(),
            collapse: false,
        }
    }
    /// Width in px at which it switches.
    #[must_use]
    pub fn breakpoint(mut self, breakpoint: f32) -> Self {
        self.breakpoint = breakpoint;
        self
    }
    /// The sidebar content.
    #[must_use]
    pub fn sidebar(mut self, sidebar: impl Bundle) -> Self {
        self.sidebar = Some(Box::new(move |l: &mut Later| l.child(sidebar)));
        self
    }
    /// The page content.
    #[must_use]
    pub fn content(mut self, content: impl Bundle) -> Self {
        self.content = Some(Box::new(move |l: &mut Later| l.child(content)));
        self
    }
    /// Sidebar width in px.
    #[must_use]
    pub fn sidebar_width(mut self, px: f32) -> Self {
        self.sidebar_width = Some(px);
        self
    }
    /// An icon-only sidebar shown while collapsed (wide layout only).
    #[must_use]
    pub fn rail(mut self, rail: impl Bundle) -> Self {
        self.rail = Some(Box::new(move |l: &mut Later| {
            l.child((crate::nav::ShellRail, rail));
        }));
        self
    }
    /// Collapsed rail width in px.
    #[must_use]
    pub fn rail_width(mut self, px: f32) -> Self {
        self.rail_width = px;
        self
    }
    /// Show the rail instead of the sidebar.
    #[must_use]
    pub fn collapsed(mut self, on: bool) -> Self {
        self.collapsed = on;
        self
    }
    /// Label of the menu button shown while the window is narrow; it opens the sidebar over
    /// the content.
    #[must_use]
    pub fn menu_label(mut self, label: impl Into<String>) -> Self {
        self.menu_label = label.into();
        self
    }
    /// Add a handle that collapses the sidebar to the rail and back (wide layout). Sends
    /// `ControlKind::Toggle(collapsed)`.
    #[must_use]
    pub fn collapse(mut self, on: bool) -> Self {
        self.collapse = on;
        self
    }
    /// The bundle to spawn: sidebar, rail, content, menu button, collapse handle.
    pub fn bundle(self) -> impl Bundle {
        let mut later = Later::default();
        let (sw, rw) = (self.sidebar_width, self.rail_width);
        if let Some(s) = self.sidebar {
            s(&mut later);
        } else {
            later.child(Node::default());
        }
        if let Some(r) = self.rail {
            r(&mut later);
        } else {
            later.child((crate::nav::ShellRail, Node::default()));
        }
        if let Some(c) = self.content {
            c(&mut later);
        }
        let label = self.menu_label;
        later.child((
            crate::nav::ShellMenuButton,
            crate::widgets::ButtonSpec::new(label, dodai_core::ButtonVariant::Ghost)
                .icon(dodai_icons::IconId::Menu)
                .bundle(),
        ));
        if self.collapse {
            later.child((
                crate::nav::ShellCollapseHandle,
                crate::widgets::ButtonSpec::new("", dodai_core::ButtonVariant::Ghost)
                    .icon(dodai_icons::IconId::ChevronLeft)
                    .bundle(),
            ));
        }
        later.then(move |e| {
            let kids: Vec<Entity> = e
                .get::<Children>()
                .map(|c| c.iter().collect())
                .unwrap_or_default();
            e.world_scope(|w| {
                if let (Some(px), Some(k)) = (sw, kids.first()) {
                    if let Some(mut n) = w.get_mut::<Node>(*k) {
                        n.width = Val::Px(px);
                    }
                }
                if let Some(k) = kids.get(1) {
                    if let Some(mut n) = w.get_mut::<Node>(*k) {
                        n.width = Val::Px(rw);
                    }
                }
            });
        });
        (
            crate::nav::responsive_shell(self.breakpoint),
            crate::nav::UiShellCollapsed(self.collapsed),
            crate::nav::UiShellDrawer::default(),
            later.into_deferred(),
        )
    }
}

impl Default for ResponsiveShell {
    fn default() -> Self {
        Self::new()
    }
}

// ------------------------------------------------------------------ theme selector

/// Pick a theme from a list.
pub struct ThemeSelector {
    theme: crate::DodaiTheme,
    popup_surface: Option<dodai_core::Surface>,
    system: bool,
}

impl ThemeSelector {
    /// A new one. Content: theme.
    pub fn new(theme: crate::DodaiTheme) -> Self {
        Self {
            theme,
            popup_surface: None,
            system: false,
        }
    }
    /// Offer "System" first: follow the OS light or dark mode instead of a fixed theme.
    #[must_use]
    pub fn system(mut self, on: bool) -> Self {
        self.system = on;
        self
    }
    /// Frost and opacity of the open list.
    #[must_use]
    pub fn popup_surface(mut self, s: dodai_core::Surface) -> Self {
        self.popup_surface = Some(s);
        self
    }
    /// The bundle to spawn.
    pub fn bundle(self) -> impl Bundle {
        let surface = self.popup_surface;
        (
            crate::themes::theme_selector_with(&self.theme, self.system),
            crate::deferred::Deferred::new(move |e| {
                let Some(over) = surface else { return };
                let kids: Vec<Entity> = e
                    .get::<Children>()
                    .map(|c| c.iter().collect())
                    .unwrap_or_default();
                e.world_scope(|w| {
                    for k in kids {
                        if w.get::<crate::interact::DisclosureBody>(k).is_some() {
                            w.entity_mut(k).insert(crate::glass::UiGlass {
                                class: Some(dodai_core::SurfaceClass::Panel),
                                over,
                                floating: true,
                            });
                        }
                    }
                });
            }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_highlighted_code_block_carries_its_text_in_coloured_spans() {
        let mut app = crate::testing::component_app();
        app.add_systems(Update, crate::deferred::run_deferred);
        let e = app
            .world_mut()
            .spawn(
                CodeBlock::new("fn main() {}\nlet x = 1;")
                    .language("rust")
                    .line_numbers(true)
                    .bundle(),
            )
            .id();
        app.update();
        app.update();
        let spans: Vec<(String, Option<dodai_core::syntax::CodeToken>)> = app
            .world_mut()
            .query::<(&TextSpan, &UiCodeSpan)>()
            .iter(app.world())
            .map(|(t, c)| (t.0.clone(), c.0))
            .collect();
        let joined: String = spans.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(joined, "1  fn main() {}\n2  let x = 1;");
        assert!(spans
            .iter()
            .any(|(t, k)| t == "fn" && *k == Some(dodai_core::syntax::CodeToken::Keyword)));
        let _ = e;
    }

    #[test]
    fn an_icon_badge_count_caps_at_99() {
        assert_eq!(count_text(7), "7");
        assert_eq!(count_text(100), "99+");
    }
}

#[cfg(test)]
mod shell_tests {
    use super::*;
    use crate::testing::component_app;
    use crate::widgets::{ControlEvent, ControlKind, ControlPointer};

    #[test]
    fn the_shell_sizes_its_sidebar_and_rail_and_keeps_the_content_third() {
        let mut app = component_app();
        let id = app
            .world_mut()
            .spawn(
                ResponsiveShell::new()
                    .sidebar(Node::default())
                    .rail(Node::default())
                    .content(Node::default())
                    .sidebar_width(200.0)
                    .rail_width(48.0)
                    .bundle(),
            )
            .id();
        for _ in 0..3 {
            app.update();
        }
        let kids: Vec<Entity> = app.world().get::<Children>(id).unwrap().iter().collect();
        assert_eq!(kids.len(), 4);
        let w = |i: usize| app.world().get::<Node>(kids[i]).unwrap().width;
        assert_eq!(w(0), Val::Px(200.0));
        assert_eq!(w(1), Val::Px(48.0));
        assert!(app.world().get::<crate::nav::ShellRail>(kids[1]).is_some());
    }

    #[test]
    fn collapsed_is_carried_to_the_shell() {
        let mut app = component_app();
        let id = app
            .world_mut()
            .spawn(ResponsiveShell::new().collapsed(true).bundle())
            .id();
        app.update();
        assert!(
            app.world()
                .get::<crate::nav::UiShellCollapsed>(id)
                .unwrap()
                .0
        );
    }

    fn narrow_app(width: f32) -> App {
        let mut app = component_app();
        let mut w = bevy::window::Window::default();
        w.resolution.set(width, 400.0);
        app.world_mut().spawn((w, bevy::window::PrimaryWindow));
        app
    }

    fn display(app: &App, e: Entity) -> Display {
        app.world().get::<Node>(e).unwrap().display
    }

    fn kids(app: &App, id: Entity) -> Vec<Entity> {
        app.world().get::<Children>(id).unwrap().iter().collect()
    }

    #[test]
    fn a_narrow_shell_hides_the_sidebar_until_the_menu_button_opens_it() {
        let mut app = narrow_app(400.0);
        let id = app
            .world_mut()
            .spawn(
                ResponsiveShell::new()
                    .sidebar(Node::default())
                    .content(Node::default())
                    .bundle(),
            )
            .id();
        for _ in 0..3 {
            app.update();
        }
        let k = kids(&app, id);
        let menu = *k
            .iter()
            .find(|e| {
                app.world()
                    .get::<crate::nav::ShellMenuButton>(**e)
                    .is_some()
            })
            .unwrap();
        assert_eq!(display(&app, k[0]), Display::None);
        assert_eq!(display(&app, menu), Display::Flex);
        app.world_mut()
            .entity_mut(menu)
            .insert(ControlPointer::Pressed);
        app.update();
        app.update();
        assert!(app.world().get::<crate::nav::UiShellDrawer>(id).unwrap().0);
        assert_eq!(display(&app, k[0]), Display::Flex);
        assert_eq!(
            app.world().get::<Node>(k[0]).unwrap().position_type,
            PositionType::Absolute
        );
    }

    #[test]
    fn a_wide_shell_hides_the_menu_button_and_shows_the_sidebar_in_flow() {
        let mut app = narrow_app(1200.0);
        let id = app
            .world_mut()
            .spawn(ResponsiveShell::new().sidebar(Node::default()).bundle())
            .id();
        for _ in 0..3 {
            app.update();
        }
        let k = kids(&app, id);
        let menu = *k
            .iter()
            .find(|e| {
                app.world()
                    .get::<crate::nav::ShellMenuButton>(**e)
                    .is_some()
            })
            .unwrap();
        assert_eq!(display(&app, menu), Display::None);
        assert_eq!(display(&app, k[0]), Display::Flex);
        assert_eq!(
            app.world().get::<Node>(k[0]).unwrap().position_type,
            PositionType::Relative
        );
    }

    #[test]
    fn the_collapse_handle_swaps_the_sidebar_for_the_rail_and_reports_it() {
        let mut app = narrow_app(1200.0);
        let id = app
            .world_mut()
            .spawn(
                ResponsiveShell::new()
                    .sidebar(Node::default())
                    .collapse(true)
                    .bundle(),
            )
            .id();
        for _ in 0..3 {
            app.update();
        }
        let k = kids(&app, id);
        let handle = *k
            .iter()
            .find(|e| {
                app.world()
                    .get::<crate::nav::ShellCollapseHandle>(**e)
                    .is_some()
            })
            .unwrap();
        app.world_mut()
            .entity_mut(handle)
            .insert(ControlPointer::Pressed);
        app.update();
        app.update();
        assert!(
            app.world()
                .get::<crate::nav::UiShellCollapsed>(id)
                .unwrap()
                .0
        );
        assert_eq!(display(&app, k[0]), Display::None);
        assert_eq!(display(&app, k[1]), Display::Flex);
        let sent = app.world().resource::<Messages<ControlEvent>>();
        let got: Vec<_> = sent.iter_current_update_messages().collect();
        assert!(got
            .iter()
            .any(|m| m.entity == id && m.kind == ControlKind::Toggle(true)));
    }
}

#[cfg(test)]
mod gap_tests {
    use super::*;

    #[test]
    fn a_code_block_gets_a_copy_button_carrying_its_text() {
        let mut app = crate::testing::component_app();
        app.world_mut()
            .spawn(CodeBlock::new("let x = 1;").copy_button(true).bundle());
        app.update();
        app.update();
        let w = app.world_mut();
        let found: Vec<String> = w
            .query::<&UiCopyText>()
            .iter(w)
            .map(|c| c.0.clone())
            .collect();
        assert_eq!(found, vec!["let x = 1;".to_string()]);
    }

    #[test]
    fn a_scroll_area_without_scrollbar_has_none() {
        let mut app = crate::testing::component_app();
        let mut commands = app.world_mut().commands();
        let e = ScrollArea::new().scrollbar(false).spawn(&mut commands).id();
        app.update();
        app.update();
        let n = app.world().entity(e).get::<Node>().unwrap();
        assert_eq!(n.scrollbar_width, 0.0);
    }

    #[cfg(feature = "icons")]
    #[test]
    fn a_weight_thickens_stroked_icons_and_a_pack_is_remembered() {
        use dodai_icons::{Glyph, StrokeStyle};
        let g = Glyph::Stroked(vec![(vec![(0.0, 0.0), (10.0, 10.0)], false)]);
        match crate::systems::with_weight(g.clone(), Some(3.5)) {
            Glyph::Lines(_, st) => assert_eq!(st.weight, 3.5),
            other => panic!("not lines: {other:?}"),
        }
        assert!(matches!(
            crate::systems::with_weight(g, None),
            Glyph::Stroked(_)
        ));
        let lines = Glyph::Lines(vec![], StrokeStyle::ROUND);
        assert!(
            matches!(crate::systems::with_weight(lines, Some(2.0)), Glyph::Lines(_, s) if s.weight == 2.0)
        );
        let i = Icon::new(IconId::Check)
            .weight(2.5)
            .pack(dodai_icons::Pack::Bold);
        assert_eq!(
            (i.weight, i.pack),
            (Some(2.5), Some(dodai_icons::Pack::Bold))
        );
    }
}
