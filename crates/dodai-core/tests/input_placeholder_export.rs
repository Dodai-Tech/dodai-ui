//! The TextInput placeholder export follows the resolved focused input hook.
use dodai_core::{export::mode_tokens_json, themes, Color, DesignSpec, InputTokens, Theme};

fn exported_placeholder(theme: &Theme) -> String {
    let json = mode_tokens_json(theme);
    let prefix = "\"input-placeholder\":{\"$type\":\"color\",\"$value\":\"";
    assert_eq!(json.matches(prefix).count(), 1, "{}", theme.id());
    json.split_once(prefix)
        .unwrap()
        .1
        .split_once("\"}")
        .unwrap()
        .0
        .to_owned()
}

fn colour(c: Color) -> String {
    if c.a == 255 {
        format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
    } else {
        format!("#{:02x}{:02x}{:02x}{:02x}", c.r, c.g, c.b, c.a)
    }
}

#[test]
fn placeholder_matches_resolved_input_for_every_theme_and_mode() {
    for theme in themes::all() {
        assert_eq!(
            exported_placeholder(&theme),
            colour(theme.input(true).placeholder),
            "{}",
            theme.id()
        );
    }
}

#[derive(Debug)]
struct CustomInput;
impl DesignSpec for CustomInput {
    fn name(&self) -> &'static str {
        "custom input placeholder"
    }

    fn input(&self, theme: &Theme, focused: bool) -> Option<InputTokens> {
        Some(InputTokens {
            background: theme.palette.background,
            border: theme.palette.border,
            text: theme.palette.text,
            placeholder: if focused {
                Color::rgba(1, 2, 3, 64)
            } else {
                Color::rgba(4, 5, 6, 255)
            },
            selection: theme.palette.selection,
        })
    }
}
static CUSTOM_INPUT: CustomInput = CustomInput;

#[test]
fn placeholder_uses_focused_hook_and_preserves_custom_alpha() {
    let theme = themes::neutral().with_spec(&CUSTOM_INPUT);
    assert_eq!(exported_placeholder(&theme), "#01020340");
    assert_ne!(
        theme.input(true).placeholder,
        theme.input(false).placeholder
    );
}
