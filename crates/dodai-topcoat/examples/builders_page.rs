//! Renders the spec-named builders onto one static page, to check them in a browser.
//!
//! `cargo run -p dodai-topcoat --example builders_page -- /tmp/builders.html [theme-index|family]`

use dodai_core::{themes, Surface};
use dodai_icons::IconId;
use dodai_topcoat::components::*;
use dodai_topcoat::html::Cx;

/// Keeps a fixed-position overlay inside a small frame.
fn boxed(inner: String) -> String {
    format!("<div style=\"position:relative;transform:translateZ(0);height:260px;overflow:hidden;border:1px dashed #8886\">{inner}</div>")
}

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "builders.html".into());
    let all = themes::all();
    // Second argument: a theme index, or a design family (cyberpunk, material, ...).
    let arg = std::env::args().nth(2).unwrap_or_default();
    let pick = arg.parse().unwrap_or_else(|_| {
        all.iter()
            .position(|t| t.meta.family.eq_ignore_ascii_case(&arg))
            .unwrap_or(0)
    });
    let theme = &all[pick.min(all.len() - 1)];
    let cx = Cx {
        theme,
        surface: Surface::INHERIT,
    };
    let rows = vec![vec!["Ann", "x"], vec!["Bob", "y"], vec!["Cy", "z"]];
    let parts: Vec<(&str, String)> = vec![
        ("Markdown", Markdown::new("# Title\n\nSome **bold** and `code`.\n\n- one\n- two\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n```rust\nlet x = 1;\n```").html(&cx)),
        ("KpiTile", KpiTile::new("Blocked ads", 49973.0).previous(44000.0).trend([3.0, 5.0, 4.0, 8.0, 6.0, 9.0, 7.0, 12.0]).trend_labels((1..=8).map(|d| format!("Dec {d}"))).html(&cx)),
        ("Sparkline", Sparkline::new([3.0, 5.0, 4.0, 8.0, 6.0]).labels(["Mon", "Tue", "Wed", "Thu", "Fri"]).html(&cx)),
        ("PieChart", PieChart::new([("Streaming", 325.0), ("Downloads", 194.0), ("Browsing", 108.0)]).donut(0.6).legend(true).selected(Some(0)).on_select("onclick=\"pick({i})\"").html(&cx)),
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
        ("DialogCard", boxed(DialogCard::new("Delete?").icon(IconId::Info).width(240).child("This cannot be undone.").action(Button::new("Cancel").html(&cx)).action(Button::new("Delete").html(&cx)).html(&cx))),
        ("FullScreenDialog", boxed(FullScreenDialog::new("Edit").action("Save").child("body").html(&cx))),
        ("CommandPalette", boxed(CommandPalette::new("").commands([Command::new("Open"), Command::new("Save").hint("Ctrl+S")]).html(&cx))),
        ("ModalDrawer", boxed(ModalDrawer::new().items([NavigationItem::new("Home"), NavigationItem::new("Files")]).html(&cx))),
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
