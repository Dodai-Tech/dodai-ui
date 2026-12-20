//! The design-token export preserves resolved tab paints, including option presence.

use std::collections::{BTreeMap, BTreeSet};

use dodai_core::{
    export::mode_tokens_json, themes, Color, DesignSpec, ItemState, SpecRef, TabTokens, Theme,
};

const STATES: [(&str, bool, bool); 4] = [
    ("idle", false, false),
    ("hovered", false, true),
    ("selected", true, false),
    ("selected-hovered", true, true),
];

// The group contains flat, non-escaped names and token objects; parse only this group so
// the test can assert its entire key set without adding a JSON dependency to core.
fn tab_group(theme: &Theme) -> BTreeMap<String, String> {
    let json = mode_tokens_json(theme);
    let body = json
        .split_once("\"tab\":{")
        .expect("tab group")
        .1
        .split_once("},\"kit\":")
        .expect("tab group end")
        .0;
    let mut entries = BTreeMap::new();
    for entry in body.split("},") {
        let (key, value) = entry.split_once(":{").expect("token object");
        let key = key.strip_prefix('"').unwrap().strip_suffix('"').unwrap();
        let value = format!("{{{}", value.trim_end_matches('}')) + "}";
        assert!(
            entries.insert(key.to_owned(), value).is_none(),
            "duplicate {key}"
        );
    }
    entries
}

fn colour(value: Option<Color>) -> String {
    let Some(c) = value else {
        return "{\"$type\":\"color\",\"$value\":\"#00000000\"}".into();
    };
    let hex = if c.a == 255 {
        format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
    } else {
        format!("#{:02x}{:02x}{:02x}{:02x}", c.r, c.g, c.b, c.a)
    };
    format!("{{\"$type\":\"color\",\"$value\":\"{hex}\"}}")
}

fn flag(value: bool) -> String {
    format!("{{\"$type\":\"boolean\",\"$value\":{value}}}")
}

fn expected(theme: &Theme) -> BTreeMap<String, String> {
    let mut entries = BTreeMap::new();
    for (name, selected, hovered) in STATES {
        let tab = theme.tab(ItemState::of(selected, hovered));
        for (field, value) in [
            ("bg", colour(tab.background)),
            ("fg", colour(Some(tab.foreground))),
            ("indicator", colour(tab.indicator)),
            ("has-bg", flag(tab.background.is_some())),
            ("has-indicator", flag(tab.indicator.is_some())),
            ("outline", flag(tab.outline)),
        ] {
            entries.insert(format!("{name}-{field}"), value);
        }
    }
    entries
}

#[test]
fn exports_all_resolved_states_and_stable_names_across_modes() {
    let names: BTreeSet<_> = STATES
        .iter()
        .flat_map(|(state, _, _)| {
            [
                "bg",
                "fg",
                "indicator",
                "has-bg",
                "has-indicator",
                "outline",
            ]
            .into_iter()
            .map(move |field| format!("{state}-{field}"))
        })
        .collect();
    for theme in themes::all() {
        let actual = tab_group(&theme);
        assert_eq!(
            actual.keys().cloned().collect::<BTreeSet<_>>(),
            names,
            "{}",
            theme.id()
        );
        assert_eq!(actual, expected(&theme), "{}", theme.id());
    }
}

#[derive(Debug)]
struct Transparent;
impl DesignSpec for Transparent {
    fn name(&self) -> &'static str {
        "transparent-tab-test"
    }
    fn tab(&self, _theme: &Theme, state: ItemState) -> Option<TabTokens> {
        Some(TabTokens {
            background: state.selected.then_some(Color::rgba(0, 0, 0, 0)),
            foreground: Color::rgba(1, 2, 3, 0),
            indicator: state.hovered.then_some(Color::rgba(0, 0, 0, 0)),
            outline: state.selected && state.hovered,
        })
    }
}
static TRANSPARENT: Transparent = Transparent;

#[test]
fn present_transparent_paints_remain_distinct_from_absent_paints() {
    let mut theme = themes::neutral();
    theme.spec = SpecRef::new(&TRANSPARENT);
    let group = tab_group(&theme);
    assert_eq!(group, expected(&theme));
    assert_eq!(group["idle-bg"], group["selected-bg"]);
    assert_eq!(group["idle-has-bg"], flag(false));
    assert_eq!(group["selected-has-bg"], flag(true));
    assert_eq!(
        group["selected-indicator"],
        group["selected-hovered-indicator"]
    );
    assert_eq!(group["selected-has-indicator"], flag(false));
    assert_eq!(group["selected-hovered-has-indicator"], flag(true));
    assert_eq!(group["selected-hovered-outline"], flag(true));
}

#[test]
fn representative_design_contracts_keep_alpha_and_presence() {
    for theme in themes::all() {
        let values = tab_group(&theme);
        let p = &theme.palette;
        match theme.meta.family {
            "material" => {
                assert_eq!(
                    values["hovered-bg"],
                    colour(Some(p.roles.on_surface.with_alpha(0.08)))
                );
                assert_eq!(
                    values["selected-hovered-bg"],
                    colour(Some(p.primary.with_alpha(0.08)))
                );
                assert_eq!(values["selected-has-bg"], flag(false));
                assert_eq!(values["selected-has-indicator"], flag(true));
            }
            "dodai" => {
                assert_eq!(values["selected-bg"], colour(Some(p.primary)));
                assert_eq!(values["selected-has-bg"], flag(true));
                assert_eq!(values["selected-has-indicator"], flag(false));
            }
            "cyberpunk" => {
                assert_eq!(values["selected-bg"], colour(Some(p.primary)));
                assert_eq!(values["selected-indicator"], colour(Some(p.primary)));
                assert_eq!(values["selected-has-bg"], flag(true));
                assert_eq!(values["selected-has-indicator"], flag(true));
            }
            "neobrutalism" => {
                assert_eq!(values["selected-outline"], flag(true));
                assert_eq!(values["selected-indicator"], colour(Some(p.border)));
            }
            _ => {}
        }
    }
}
