//! The exported menu-row minimum follows the resolved spec, not a design approximation.
use dodai_core::{export::mode_tokens_json, themes, DesignSpec, Theme};

fn exported_minimum(theme: &Theme) -> f32 {
    let json = mode_tokens_json(theme);
    let prefix = "\"menu-row-min-height\":{\"$type\":\"dimension\",\"$value\":\"";
    assert_eq!(json.matches(prefix).count(), 1, "{}", theme.id());
    let tail = json.split_once(prefix).unwrap().1;
    tail.split_once("px\"}").unwrap().0.parse().unwrap()
}

#[test]
fn menu_row_minimum_matches_every_resolved_theme_and_density() {
    for theme in themes::all() {
        for density in [0.8, 1.0, 1.25] {
            let resolved = theme.clone().with_density(density);
            let actual = exported_minimum(&resolved);
            assert!(
                (actual - resolved.menu_row_height()).abs() < 0.0006,
                "{} at density {density}: {actual} vs {}",
                theme.id(),
                resolved.menu_row_height()
            );
        }
    }
}

#[test]
fn built_in_default_designs_have_expected_minimums() {
    for (enabled, id, expected) in [
        (cfg!(feature = "cyberpunk"), "cyberpunk", 38.4),
        (cfg!(feature = "dodai"), "dodai", 38.4),
        (cfg!(feature = "material"), "material", 48.0),
        (cfg!(feature = "neobrutalism"), "neobrutalism", 32.0),
        (cfg!(feature = "swiss"), "swiss", 32.0),
    ] {
        if enabled {
            let theme = themes::by_id(id).expect("enabled design has a default theme");
            assert!((exported_minimum(&theme) - expected).abs() < 0.001, "{id}");
        }
    }
}

#[derive(Debug)]
struct CustomRows;
impl DesignSpec for CustomRows {
    fn name(&self) -> &'static str {
        "custom rows"
    }

    fn menu_row_height(&self, theme: &Theme) -> Option<f32> {
        Some(theme.shape.control_height + 13.125)
    }
}
static CUSTOM_ROWS: CustomRows = CustomRows;

#[test]
fn exported_minimum_honors_custom_override_and_density() {
    let theme = themes::neutral().with_spec(&CUSTOM_ROWS);
    for density in [0.8, 1.0, 1.25] {
        let resolved = theme.clone().with_density(density);
        let expected = resolved.shape.control_height + 13.125;
        assert_eq!(resolved.menu_row_height(), expected);
        assert!((exported_minimum(&resolved) - expected).abs() < 0.0006);
    }
}
