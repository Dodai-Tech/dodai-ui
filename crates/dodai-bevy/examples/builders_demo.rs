//! The spec-named builders on one page, for a quick look. `DODAI_SHOT=path` saves a screenshot.
#![allow(clippy::vec_init_then_push)]

use bevy::prelude::*;
use dodai_bevy::builders::{Banner, Card, CodeBlock, DataTable, Rating, Select};
use dodai_bevy::prelude::*;
use dodai_core::{CardVariant, Tone};

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    let root = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(Val::Px(24.0)),
            row_gap: Val::Px(14.0),
            align_items: AlignItems::Start,
            ..default()
        })
        .id();
    let mut kids = Vec::new();
    kids.push(
        Banner::new(Tone::Info)
            .message("Dismissible banner")
            .dismissible(true)
            .spawn(&mut commands)
            .id(),
    );
    kids.push(
        Alert::new(Tone::Warning)
            .message("Banner alert")
            .banner(true)
            .spawn(&mut commands)
            .id(),
    );
    kids.push(Badge::new("3", Tone::Danger).spawn(&mut commands).id());
    kids.push(
        commands
            .spawn(Avatar::new("AB").tone(Tone::Success).solid(true).bundle())
            .id(),
    );
    kids.push(commands.spawn(Checkbox::new(true).bundle()).id());
    kids.push(Slider::new(0.4).spawn(&mut commands).id());
    kids.push(ProgressBar::new(0.6).wavy(true).spawn(&mut commands).id());
    kids.push(
        Card::new(CardVariant::Filled)
            .width(320.0)
            .headline("Headline")
            .supporting("Supporting text")
            .spawn(&mut commands)
            .id(),
    );
    let cols = vec![
        dodai_bevy::data::Column::new("Name"),
        dodai_bevy::data::Column::new("Qty")
            .numeric(true)
            .sortable(),
    ];
    let rows = vec![
        vec!["Apple".into(), "3".into()],
        vec!["Pear".into(), "12".into()],
        vec!["Plum".into(), "7".into()],
    ];
    kids.push(
        commands
            .spawn(
                DataTable::new()
                    .columns(cols)
                    .rows(rows)
                    .selectable(true)
                    .height(140.0)
                    .bundle(),
            )
            .id(),
    );
    kids.push(
        commands
            .spawn(
                CodeBlock::new("fn main() {\n    let n = 42;\n}")
                    .language("rust")
                    .line_numbers(true)
                    .bundle(),
            )
            .id(),
    );
    kids.push(
        commands
            .spawn(Select::new().options(["One", "Two"]).selected(1).bundle())
            .id(),
    );
    kids.insert(2, commands.spawn(Rating::new(2.5).half(true).bundle()).id());
    commands.entity(root).add_children(&kids);
}

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins)
        .add_plugins(DodaiUiPlugin::default().with_scanlines(false))
        .add_systems(Startup, setup);
    if let Ok(path) = std::env::var("DODAI_SHOT") {
        app.add_systems(
            Update,
            move |mut c: Commands, mut n: Local<u32>, mut exit: MessageWriter<AppExit>| {
                *n += 1;
                if *n == 60 {
                    c.spawn(bevy::render::view::screenshot::Screenshot::primary_window())
                        .observe(bevy::render::view::screenshot::save_to_disk(path.clone()));
                }
                if *n == 90 {
                    exit.write(AppExit::Success);
                }
            },
        );
    }
    app.run();
}
