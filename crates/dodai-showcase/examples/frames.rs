//! One window with a grid of components, drawn like the design file's component frames, for
//! `scripts/compare-frames.nu`. Prints the grid on stdout as tab-separated lines:
//! `window W H`, then `name X Y W H` (component origin and cell size, in window points).
//!
//! `DODAI_THEME=<theme id>` picks the design. Add a component by adding one entry to [`frames`]:
//! the name must be the design frame's name. `DODAI_FRAME_PILOT=material` selects only the
//! default Material Button and TextInput comparison frames; `material-progressbar` selects only
//! the Material ProgressBar; `material-iconbutton` selects only the default idle Ghost IconButton.

use dodai_core::Tone;
use dodai_gpui::{
    hsla, theme_of, Accordion, Alert, Badge, Breadcrumb, Button, Checkbox, Chip, CircularProgress,
    CodeBlock, Divider, Fab, Heading, IconButton, IndeterminateBar, Kbd, Knob, Label, ListItem,
    Menu, MenuItem, Mono, Muted, NumberStepper, Pagination, ProgressBar, Rating, SearchBar,
    Segmented, Skeleton, Stepper, Tag, TextInput, Toast, Toggle,
};
use gpui::prelude::*;
use gpui::{div, px, size, AnyElement, App, Bounds, Context, Entity, Window, WindowOptions};

/// Space between cells and around the grid, in points.
const GAP: f32 = 24.0;
/// Extra room in each cell beyond the design frame's size.
const SLACK: f32 = 40.0;
/// The grid wraps to a new row past this width.
const MAX_WIDTH: f32 = 1600.0;

type Make = fn(Option<&Entity<TextInput>>) -> AnyElement;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FrameMode {
    Legacy,
    Material,
    MaterialProgressBar,
    MaterialIconButton,
    MaterialDivider,
}

impl FrameMode {
    fn parse(value: Option<&str>) -> Result<Self, &str> {
        match value {
            None => Ok(Self::Legacy),
            Some("material") => Ok(Self::Material),
            Some("material-progressbar") => Ok(Self::MaterialProgressBar),
            Some("material-iconbutton") => Ok(Self::MaterialIconButton),
            Some("material-divider") => Ok(Self::MaterialDivider),
            Some(value) => Err(value),
        }
    }
}

fn progress_bar(_: Option<&Entity<TextInput>>) -> AnyElement {
    div()
        .w(px(220.0))
        .child(ProgressBar::new(140.0 / 220.0))
        .into_any_element()
}

/// A 200 px horizontal rule, the width the Components page uses. The pilot reuses this factory so a
/// capture and the legacy grid cannot drift apart.
fn divider(_: Option<&Entity<TextInput>>) -> AnyElement {
    div().w(px(200.0)).child(Divider::new()).into_any_element()
}

/// Every component of the grid, by design-frame name.
fn frames() -> Vec<(&'static str, Make)> {
    vec![
        ("Toggle states", |_| {
            div()
                .flex()
                .gap(px(16.0))
                .child(Toggle::new("sw-on", true))
                .child(Toggle::new("sw-off", false))
                .into_any_element()
        }),
        ("Checkbox states", |_| {
            div()
                .flex()
                .gap(px(16.0))
                .child(Checkbox::new("cb-on", true))
                .child(Checkbox::new("cb-off", false))
                .child(Checkbox::new("cb-mix", false).indeterminate(true))
                .into_any_element()
        }),
        ("Stepper", |_| {
            Stepper::new(["Cart", "Ship", "Pay"], 1).into_any_element()
        }),
        ("Skeleton", |_| {
            div()
                .w(px(200.0))
                .child(Skeleton::new("sk").playback(dodai_core::motion::Playback::Stopped))
                .into_any_element()
        }),
        ("IndeterminateBar", |_| {
            div()
                .w(px(220.0))
                .child(
                    IndeterminateBar::new("ib-bar").playback(dodai_core::motion::Playback::Stopped),
                )
                .into_any_element()
        }),
        ("CircularProgress", |_| {
            CircularProgress::new(0.6).into_any_element()
        }),
        ("NumberStepper", |_| {
            NumberStepper::new("ns", 3).into_any_element()
        }),
        ("CodeBlock", |_| {
            CodeBlock::new("cbk", "fn main() {\n    run();\n}").into_any_element()
        }),
        ("Segmented", |_| {
            Segmented::new("seg", ["Day", "Week", "Month"]).into_any_element()
        }),
        ("Accordion", |_| {
            div()
                .w(px(320.0))
                .child(
                    Accordion::new("acc")
                        .item("First", "Body of the first")
                        .item("Second", "Body of the second"),
                )
                .into_any_element()
        }),
        ("Menu", |_| {
            div()
                .w(px(200.0))
                .child(Menu::new("menu").items([MenuItem::new("Open"), MenuItem::new("Save")]))
                .into_any_element()
        }),
        ("ListItem", |_| {
            div()
                .w(px(561.0))
                .flex()
                .flex_col()
                .child(
                    ListItem::new("li", "Selected row")
                        .supporting("Supporting text")
                        .icon(dodai_gpui::icons::IconName::Folder)
                        .selected(true),
                )
                .into_any_element()
        }),
        ("SearchBar", |_| {
            div()
                .w(px(300.0))
                .child(SearchBar::new("sb"))
                .into_any_element()
        }),
        ("ProgressBar", progress_bar),
        ("Tag", |_| {
            div()
                .flex()
                .gap(px(8.0))
                .child(Tag::new("Info", Tone::Info).solid(true))
                .child(Tag::new("Done", Tone::Success).solid(true))
                .child(Tag::new("Wait", Tone::Warning).solid(true))
                .child(Tag::new("Error", Tone::Danger).solid(true))
                .into_any_element()
        }),
        ("Kbd", |_| Kbd::new("⌘ K").into_any_element()),
        ("Heading / Text / Label", |_| {
            div()
                .flex()
                .flex_col()
                .child(Heading::new("Heading").level(1))
                .child(Label::new("Body text"))
                .child(Muted::new("Label"))
                .child(Mono::new("Mono 0x2A"))
                .into_any_element()
        }),
        ("Mono / Muted", |_| {
            div()
                .flex()
                .flex_col()
                .child(Mono::new("fn main()"))
                .child(Muted::new("muted caption"))
                .into_any_element()
        }),
        ("Fab", |_| Fab::new("f", "+").into_any_element()),
        ("IconButton", |_| {
            IconButton::new("ib", "+")
                .icon(dodai_gpui::icons::IconName::Heart)
                .variant(dodai_core::ButtonVariant::Outline)
                .into_any_element()
        }),
        ("Rating", |_| Rating::new("r", 3.0).into_any_element()),
        ("Knob", |_| Knob::new("k", 0.5).into_any_element()),
        ("Pagination", |_| {
            Pagination::new("pg", 2, 10).into_any_element()
        }),
        ("Breadcrumb", |_| {
            Breadcrumb::new("bc", ["Home", "Library", "Data"]).into_any_element()
        }),
        ("Toast", |_| {
            Toast::new(Tone::Success, "Saved").into_any_element()
        }),
        ("Banner", |_| {
            div()
                .w(px(360.0))
                .child(Alert::new(Tone::Info, "Update available").banner(true))
                .into_any_element()
        }),
        ("Chip states", |_| {
            Chip::new("c", "Assist").into_any_element()
        }),
        ("IconBadge", |_| {
            Badge::new("3", Tone::Danger).into_any_element()
        }),
        ("Divider", divider),
    ]
}

/// Only these matching frame names are laid out in the opt-in Material pilot.
fn material_pilot_frames() -> Vec<(&'static str, Make)> {
    vec![
        ("Button", |_| {
            Button::new("pilot-button", "Button").into_any_element()
        }),
        ("TextInput", |input| {
            div()
                .w(px(200.0))
                .child(input.expect("Material pilot needs its input").clone())
                .into_any_element()
        }),
    ]
}

/// Default idle Ghost icon button with the design file's vector heart, as in the Components page.
/// The glyph is the accessible text fallback; the vector icon replaces it visually, so no text is
/// drawn. The legacy `IconButton` frame above stays on its documented Outline variant.
fn icon_button(_: Option<&Entity<TextInput>>) -> AnyElement {
    IconButton::new("pilot-iconbutton", "Heart")
        .icon(dodai_gpui::icons::IconName::Heart)
        .into_any_element()
}

/// Where each component sits: a shelf layout of cells the size of the design frame (read from the
/// tab-separated `name w h` file in `DODAI_SIZES`), `GAP` apart, so nothing overlaps.
struct Layout {
    cells: Vec<(&'static str, Make, f32, f32, f32, f32)>,
    width: f32,
    height: f32,
}

fn layout(mode: FrameMode) -> Layout {
    let sizes: std::collections::HashMap<String, (f32, f32)> = std::env::var("DODAI_SIZES")
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Some((
                f.first()?.to_string(),
                (f.get(1)?.parse().ok()?, f.get(2)?.parse().ok()?),
            ))
        })
        .collect();
    layout_with_sizes(mode, &sizes)
}

fn layout_with_sizes(
    mode: FrameMode,
    sizes: &std::collections::HashMap<String, (f32, f32)>,
) -> Layout {
    let (mut x, mut y, mut row_h, mut width) = (GAP, GAP, 0.0f32, 0.0f32);
    let mut cells = Vec::new();
    let selected = match mode {
        FrameMode::Legacy => frames(),
        FrameMode::Material => material_pilot_frames(),
        FrameMode::MaterialProgressBar => vec![("ProgressBar", progress_bar as Make)],
        FrameMode::MaterialIconButton => vec![("IconButton", icon_button as Make)],
        FrameMode::MaterialDivider => vec![("Divider", divider as Make)],
    };
    for (name, make) in selected {
        // room beyond the design frame, so a component that comes out bigger is shown whole
        let (w, h) = sizes.get(name).copied().unwrap_or((300.0, 140.0));
        let (w, h) = (w + SLACK, h + SLACK);
        if x > GAP && x + w > MAX_WIDTH {
            (x, y, row_h) = (GAP, y + row_h + GAP, 0.0);
        }
        cells.push((name, make, x, y, w, h));
        width = width.max(x + w + GAP);
        row_h = row_h.max(h);
        x += w + GAP;
    }
    Layout {
        cells,
        width,
        height: y + row_h + GAP,
    }
}

struct Grid {
    input: Option<Entity<TextInput>>,
    mode: FrameMode,
}

impl Render for Grid {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bg = hsla(theme_of(cx).palette.background);
        let mut root = div().size_full().bg(bg).relative();
        let probe = std::env::var("DODAI_PROBE").is_ok_and(|v| v == "1");
        for (_, make, x, y, w, h) in layout(self.mode).cells {
            if probe {
                // alignment self-test: a magenta square at each cell origin, read by `dodai-diff probe`
                root = root.child(
                    div()
                        .absolute()
                        .left(px(x))
                        .top(px(y))
                        .size(px(16.0))
                        .bg(gpui::rgb(0xff00ff)),
                );
                continue;
            }
            root = root.child(
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(w))
                    .h(px(h))
                    .child(div().flex().child(make(self.input.as_ref()))),
            );
        }
        root
    }
}

fn main() {
    let selector = match std::env::var("DODAI_FRAME_PILOT") {
        Ok(value) => Some(value),
        Err(std::env::VarError::NotPresent) => None,
        Err(err) => panic!("invalid DODAI_FRAME_PILOT: {err}"),
    };
    let mode = FrameMode::parse(selector.as_deref())
        .unwrap_or_else(|value| panic!("unsupported DODAI_FRAME_PILOT: {value}"));
    let lay = layout(mode);
    let (w, h) = (lay.width, lay.height);
    dodai_showcase::application().run(move |cx: &mut App| {
        let mut sw = dodai_core::switcher();
        if let Ok(id) = std::env::var("DODAI_THEME") {
            sw.select(&id);
        }
        dodai_gpui::install_switcher(cx, sw);
        dodai_gpui::motion::set_enabled(cx, false);
        // the biggest display: the frames sit well there and a lock or covering window is rare
        let big = cx
            .displays()
            .into_iter()
            .max_by_key(|d| {
                let b = d.bounds();
                (f32::from(b.size.width) * f32::from(b.size.height)) as i64
            })
            .map(|d| d.id());
        let bounds = Bounds::centered(big, size(px(w), px(h)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
                display_id: big,
                ..Default::default()
            },
            move |window, cx| {
                // The platform can adjust the requested size. Crop against the actual viewport.
                let viewport = window.viewport_size();
                let (width, height) = (f32::from(viewport.width), f32::from(viewport.height));
                println!("window\t{width}\t{height}");
                for (name, _, x, y, w, h) in &lay.cells {
                    println!("{name}\t{x}\t{y}\t{w}\t{h}");
                }
                cx.new(|cx| Grid {
                    input: (mode == FrameMode::Material)
                        .then(|| cx.new(|cx| TextInput::new(cx).placeholder("Placeholder"))),
                    mode,
                })
            },
        )
        .detach();
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_pilot_layout_uses_only_the_two_target_frames() {
        let sizes = std::collections::HashMap::from([
            ("Button".to_string(), (92.0, 40.0)),
            ("TextInput".to_string(), (200.0, 40.0)),
            ("Tag".to_string(), (20.0, 20.0)),
        ]);
        let pilot = layout_with_sizes(FrameMode::Material, &sizes);
        assert_eq!(pilot.cells.len(), 2);
        assert_eq!(pilot.cells[0].0, "Button");
        assert_eq!(pilot.cells[1].0, "TextInput");
        assert_eq!((pilot.cells[0].2, pilot.cells[0].3), (GAP, GAP));
        assert_eq!((pilot.cells[0].4, pilot.cells[0].5), (132.0, 80.0));
        assert_eq!((pilot.cells[1].4, pilot.cells[1].5), (240.0, 80.0));
        assert_eq!(pilot.cells[1].2, GAP + 132.0 + GAP);
        assert_eq!((pilot.width, pilot.height), (444.0, 128.0));
    }

    #[test]
    fn progressbar_pilot_has_one_cell_with_expected_bounds() {
        let sizes = std::collections::HashMap::from([
            ("ProgressBar".to_string(), (220.0, 4.0)),
            ("Button".to_string(), (92.0, 40.0)),
        ]);
        let pilot = layout_with_sizes(FrameMode::MaterialProgressBar, &sizes);
        assert_eq!(pilot.cells.len(), 1);
        let (name, make, x, y, w, h) = pilot.cells[0];
        assert_eq!(name, "ProgressBar");
        assert!(std::ptr::fn_addr_eq(make, progress_bar as Make));
        assert_eq!((x, y, w, h), (24.0, 24.0, 260.0, 44.0));
        assert_eq!((pilot.width, pilot.height), (308.0, 92.0));
        let legacy = frames().into_iter().find(|frame| frame.0 == name).unwrap();
        assert!(std::ptr::fn_addr_eq(legacy.1, make));
    }

    #[test]
    fn iconbutton_pilot_has_one_cell_and_matches_the_fixture_size() {
        let sizes = std::collections::HashMap::from([
            ("IconButton".to_string(), (40.0, 40.0)),
            ("ProgressBar".to_string(), (220.0, 4.0)),
        ]);
        let pilot = layout_with_sizes(FrameMode::MaterialIconButton, &sizes);
        assert_eq!(pilot.cells.len(), 1);
        let (name, make, x, y, w, h) = pilot.cells[0];
        assert_eq!(name, "IconButton");
        assert!(std::ptr::fn_addr_eq(make, icon_button as Make));
        assert_eq!((x, y, w, h), (GAP, GAP, 80.0, 80.0));
        assert_eq!((pilot.width, pilot.height), (128.0, 128.0));
        let legacy = frames()
            .into_iter()
            .find(|frame| frame.0 == "IconButton")
            .unwrap();
        assert!(
            !std::ptr::fn_addr_eq(legacy.1, make),
            "pilot must not reuse the Outline frame"
        );
    }

    #[test]
    fn divider_pilot_has_one_cell_and_reuses_the_legacy_factory() {
        let sizes = std::collections::HashMap::from([
            ("Divider".to_string(), (200.0, 1.0)),
            ("ProgressBar".to_string(), (220.0, 4.0)),
        ]);
        let pilot = layout_with_sizes(FrameMode::MaterialDivider, &sizes);
        assert_eq!(pilot.cells.len(), 1);
        let (name, make, x, y, w, h) = pilot.cells[0];
        assert_eq!(name, "Divider");
        assert!(std::ptr::fn_addr_eq(make, divider as Make));
        assert_eq!((x, y, w, h), (GAP, GAP, 240.0, 41.0));
        assert_eq!((pilot.width, pilot.height), (288.0, 89.0));
        let legacy = frames().into_iter().find(|frame| frame.0 == name).unwrap();
        assert!(std::ptr::fn_addr_eq(legacy.1, make));
    }

    #[test]
    fn selector_accepts_only_supported_modes() {
        assert_eq!(FrameMode::parse(None), Ok(FrameMode::Legacy));
        assert_eq!(FrameMode::parse(Some("material")), Ok(FrameMode::Material));
        assert_eq!(
            FrameMode::parse(Some("material-progressbar")),
            Ok(FrameMode::MaterialProgressBar)
        );
        assert_eq!(
            FrameMode::parse(Some("material-iconbutton")),
            Ok(FrameMode::MaterialIconButton)
        );
        assert_eq!(
            FrameMode::parse(Some("material-divider")),
            Ok(FrameMode::MaterialDivider)
        );
        assert_eq!(FrameMode::parse(Some("")), Err(""));
        assert_eq!(FrameMode::parse(Some("other")), Err("other"));
    }

    #[test]
    fn default_layout_keeps_all_legacy_frames() {
        let expected: Vec<_> = frames().iter().map(|(name, _)| *name).collect();
        let actual: Vec<_> = layout_with_sizes(FrameMode::Legacy, &Default::default())
            .cells
            .iter()
            .map(|cell| cell.0)
            .collect();
        assert_eq!(actual, expected);
        assert!(!actual.contains(&"Button"));
        assert!(!actual.contains(&"TextInput"));
    }
}
