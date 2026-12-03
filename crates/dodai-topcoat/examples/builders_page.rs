//! Renders the spec-named builders onto one static page, to check them in a browser.
//!
//! `cargo run -p dodai-topcoat --example builders_page -- /tmp/builders.html [theme-index]`

use dodai_core::{themes, Surface};
use dodai_icons::IconId;
use dodai_topcoat::components::*;
use dodai_topcoat::html::Cx;

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "builders.html".into());
    let pick: usize = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let all = themes::all();
    let theme = &all[pick.min(all.len() - 1)];
    let cx = Cx {
        theme,
        surface: Surface::INHERIT,
    };
    let rows = vec![vec!["Ann", "x"], vec!["Bob", "y"], vec!["Cy", "z"]];
    let parts: Vec<(&str, String)> = vec![
        ("Markdown", Markdown::new("# Title\n\nSome **bold** and `code`.\n\n- one\n- two\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n```rust\nlet x = 1;\n```").html(&cx)),
        ("Clock", Clock::new().html(&cx)),
        ("Timer", Timer::seconds(90).html(&cx)),
        ("TapTempo", TapTempo::new(120.0).html(&cx)),
        ("DataTable", DataTable::new(["Name", "Val"]).rows(rows).selected([1]).height(120).html(&cx)),
        ("TagField", TagField::new(["a", "b"]).html(&cx)),
        ("FileDropZone", FileDropZone::new().hint("png, jpg").html(&cx)),
        ("ColorPicker", ColorPicker::new((0..8).map(|i| dodai_core::Color::hex(0x202020 * (i + 1) + 0x404040))).selected(2).columns(4).html(&cx)),
        ("PageGrid", PageGrid::new(3).cell(2, "wide").cell(1, "narrow").html(&cx)),
        ("SnapStack", SnapStack::new().items(["one", "two"]).height(60).html(&cx)),
        ("DateTimePicker", DateTimePicker::new(2025, 3).selected(9).time(15, 30).html(&cx)),
        ("FabMenu", FabMenu::new(IconId::Plus).items([(IconId::Home, "Home")]).open().html(&cx)),
    ];
    let body: String = parts
        .iter()
        .map(|(n, h)| format!("<section><h4>{n}</h4>{h}</section>"))
        .collect();
    let css = dodai_topcoat::stylesheet(theme);
    let page = format!(
        "<!doctype html><meta charset=utf-8><style>{css}body{{background:var(--dodai-surface);color:var(--dodai-text);font-family:var(--dodai-font-body);padding:16px;display:grid;grid-template-columns:repeat(3,1fr);gap:16px}}section{{min-width:0}}h4{{margin:0 0 6px;opacity:.6}}</style>{body}"
    );
    std::fs::write(path, page).unwrap();
}
