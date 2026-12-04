# Naming

One spec (`dist/design/spec/*.md`), one vocabulary. Every toolkit exposes the same public names, spelled
the way its language spells them. Internals are free.

## Components
- PascalCase noun, the spec's name: `Badge`, `DataTable`, `SegmentedControl`. No toolkit prefix
  (`Ui`, `Dodai`, `L`) on the public name; the crate path is the namespace.
- Variants of one component are a property (`variant`), not a new component (`ButtonDisabled` is wrong).

## Properties
- snake_case in Rust, camelCase in JS/CSS-in-props, kebab-case for CSS classes and attributes
  (`cut_gap` / `cutGap` / `cut-gap`). Same words, same order, in every toolkit.
- Boolean flags are adjectives, not questions: `disabled`, `elevated`, `dismissible`
  (never `is_disabled`, `set_disabled`, `with_disabled`).
- Value properties are nouns: `size`, `tone`, `variant`, `width`, `height`.
- Collections add one entry per call with the singular: `item`, `tab`, `column`.
- A flag takes an optional bool where the language allows (`disabled(true)`); a bare call means true.

## Events
- Spec name is the past-tense-free noun or verb the user did: `click`, `change`, `select`, `dismiss`,
  `toggle`, `submit`.
- Rust builders prefix `on_` (`on_select`); other toolkits use their own handler convention
  (`onSelect`, `on-select`, a message variant `Select`). The stem is always the spec's.

## Constructors
- `new(content...)` takes exactly the spec's *Content* items, in order, and nothing else.
- Everything else is a property method. No positional "options" arguments.
- A component with a bundle/element conversion ends the chain with the toolkit's own verb
  (`bundle()`, `into_element()`, `view()`); that verb is not part of the spec.

## Enums and values
- Variant names are PascalCase and identical to the token names (`Tone::Warning`, `ButtonVariant::Outlined`).

## Checking
`nu scripts/design.nu conform <toolkit>` lists the spec names a toolkit lacks. Deviations are bugs, not
styles: rename the toolkit, or change the spec for everyone.

## Exceptions

- **Host-framework clashes.** A component whose name is also a type of the host framework stays out of the toolkit's prelude and is reached through a module (bevy: `builders::Button`, `builders::Text`, `builders::Image`).
- **Message-based toolkits (bevy).** Events are not callbacks: a control sends one `ControlEvent { entity, kind }` message, and `kind` uses the spec stem as the variant name (`Click`, `Toggle`, `Select`, `Close`, `Add`, `Change`, `ChangeRange`, `ChangeText`).
- **Events in bevy** also include `Remove`, `Dismiss`, `Sort`, `Finish`, `Complete`, `Run(index)`, `Submit`, `Month(year, month)` and `Time(hour, minute)`. `conform` counts them for the components that send them (the `$sends` table in `scripts/design.nu`).
- **Spawn or bundle.** A bevy builder whose properties add children or change which components exist ends in `.spawn(&mut commands)`; the others end in `.bundle()`. Properties that must act on the entity after it exists go through `deferred::Later`.

### Spec names bevy does not carry

These are shaped by gpui's retained element tree or by a platform service bevy does not have, so a bevy property of the same name would do nothing:

| component | names | why |
| --- | --- | --- |
| `Follow` | `animate`, `interactive`, `self_moving`, `focus`, `response` | bevy has no instruments or charts to follow data; its pace is `UiPace`/`UiMotion`, and focus is a gpui element callback |
| `SelectionTrack` | `container`, `item` | gpui bounds-recording plumbing (bevy measures with layout) |
| `ScrollSpy` | `pin`, `release`, `current` | needs a gpui `ScrollHandle` |
| `DodaiTooltip` | `text` | gpui builds the tooltip from a closure |
| `TextInput` | `text` | a getter; read `UiTextInput::value` |
| `Image` | `url` | no network loader in bevy_ui |
| `ScrollArea` | `scrollbar` | bevy_ui draws no scrollbars |
| `Live` | `advance`, `scroll` | gpui animation-clock hooks |
| `FrostedScene` | `mesh`, `pixels`, `panel` | gpui image generation and absolute panels |
| `DesignSystemSelector` | `popup_surface` | bevy's is a row of chips, not a dropdown, so there is no popup |
| `Icon` | `weight`, `pack` | bevy rasterises from the theme's pack |
| `CodeBlock` | `copy_button`, `scrollbar` | no clipboard in bevy; bevy_ui draws no scrollbars |

## Chart interaction (every chart)

Every chart that draws items (bars, slices, points, nodes) behaves the same way:

- **Hover** pops the item forward, dims the others a little and shows a bubble: the item's label,
  one line per series, the total when there are several, and `click to select` /
  `click to deselect`.
- **The bubble follows the focus**: it shows for the hovered item and stays open on the
  selected one until the selection is cleared (hover wins while the pointer is elsewhere).
- **Single selection**: a click selects one item (outlined, the others dimmed); a second click
  on it, or a click on empty space, clears it. One item at a time.
- Properties: `interactive` (off = a plain picture), `selected` (the app owns the selection;
  `None` = nothing selected; without it the chart keeps its own), events `on_select` (new
  selection, `None` when cleared) and `on_focus` (hovered, else selected).
- Popup properties: `popup` (bool, default on), `popup_title` (heading per item), `popup_with`
  (body per item, replaces the chart's lines), `popup_placement` (`Beside` default: right of the item, flips left at the window edge; `Over`, `Above`,
  `Beside`), `popup_pinned` (default on: the selected item's popup stays open; off = hover only).
