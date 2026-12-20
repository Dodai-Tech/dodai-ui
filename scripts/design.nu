#!/usr/bin/env nu
# Build the design-tool files (OpenPencil / Figma `.fig`) from the same sources as the code.
#
#   nu scripts/design.nu catalog   write dist/design/components.json (every component and the toolkits that have it)
#   nu scripts/design.nu build     write dist/design/dodai.fig (tokens as variables, component catalog, Button)
#   nu scripts/design.nu spec      write dist/design/spec/<system>.md, the written spec of every design system
#   nu scripts/design.nu verify    fail when the built .fig does not carry exactly the token variables
#   nu scripts/design.nu check     fail when dist/design/components.json is stale (CI)
#
# Tokens come from `cargo run -p dodai-topcoat --example export -- dist` (dist/design/<system>/<theme>.tokens.json):
# a folder is a variable collection, a file a mode. Needs bun for `build` (runs `@open-pencil/cli`).

use lib/parity.nu [component-matrix, toolkits]
use lib/design_verify.nu [token-paths variable-differences]

def catalog-json []: nothing -> string {
    {
        toolkits: (toolkits | get id)
        components: (component-matrix)
    } | to json --indent 2
}

def "main catalog" [] {
    catalog-json | save --force dist/design/components.json
    print "wrote dist/design/components.json"
}

def "main check" [] {
    let want = (catalog-json)
    if (not ("dist/design/components.json" | path exists)) or ((open --raw dist/design/components.json) != $want) {
        error make { msg: "dist/design/components.json is stale: run `nu scripts/design.nu catalog` and commit it" }
    }
    for f in (spec-files) {
        if (not ($f.path | path exists)) or ((open --raw $f.path) != $f.text) {
            error make { msg: $"($f.path) is stale: run `nu scripts/design.nu spec` and commit it" }
        }
    }
    print "design catalog and spec: up to date"
}

# Each runner returns a `complete` record. Never write the output until every job has finished.
# Four workers bound simultaneous OpenPencil processes and retain input-order diagnostics.
export def run-fixture-checks [jobs: list<record>, runner: closure] {
    let results = ($jobs | par-each --threads 4 --keep-order { |job|
        try {
            let result = (do $runner $job)
            if $result.exit_code != 0 {
                {name: $job.name, problem: $"process exited ($result.exit_code): ($result.stderr | str trim)"}
            } else {
                let parsed = (try { $result.stdout | from json } catch { null })
                if (($parsed | describe) !~ '^list') or (($parsed | where { ($in | describe) != 'string' } | length) > 0) {
                    {name: $job.name, problem: "checker did not return a JSON array of strings"}
                } else if ($parsed | is-not-empty) {
                    let detail = ($parsed | str join '; ' | str trim)
                    {name: $job.name, problem: (if $detail == "" { "checker returned a blank mismatch" } else { $detail })}
                } else {
                    {name: $job.name, problem: ""}
                }
            }
        } catch { |err|
            {name: $job.name, problem: $"checker failed: ($err.msg)"}
        }
    })
    let failures = ($results | where problem != "" | each { |r| $"($r.name) fixture mismatch: ($r.problem)" })
    if ($failures | is-not-empty) { error make { msg: ($failures | str join "\n") } }
}

def "main build" [--out: string = "dist/design/dodai.fig", --font-system: string = ""] {
    if $font_system != "" {
        if ($out | path expand) == ("dist/design/dodai.fig" | path expand) { error make { msg: "--font-system requires an explicit --out, separate from the default design file" } }
        let systems = (ls dist/design | where type == dir | where { ($in.name | path basename) != "spec" } | get name | each { path basename })
        if $font_system not-in $systems { error make { msg: $"unknown design system: ($font_system)" } }
    }
    let tmp = (mktemp --directory)
    let base = $"($tmp)/base.html"
    "<div></div>" | save --force $base
    let fig = $"($tmp)/dodai.fig"
    ^bunx @open-pencil/cli import $base -o $fig | ignore

    # One import call per system: each folder is a collection, each file a mode.
    for entry in (ls dist/design | where type == dir | where { ($in.name | path basename) != "spec" } | sort-by name) {
        let dir = ($entry.name | path expand)
        let system = ($dir | path basename)
        # The design's own theme first: it becomes the collection's default mode, the one the
        # baked shapes (charts, icons, textures) are drawn in.
        let all = (glob $"($dir)/*.tokens.json" | sort)
        let own = ($all | where { ($in | path basename) == $"($system).tokens.json" })
        let rest = ($all | where { ($in | path basename) != $"($system).tokens.json" })
        let files = (($own | append $rest) | each { |f|
            { path: $"($system)/($f | path basename)", text: (open --raw $f) }
        })
        { files: $files } | to json | save --force $"($tmp)/args.json"
        let res = (^bunx @open-pencil/cli tool call import_design_tokens $fig --args-file $"($tmp)/args.json" --write | lines | where { $in !~ '^Written to' } | str join "\n" | from json)
        print $"($system): ($res.added) variables, ($res.skipped | length) skipped"
    }

    let plots = (glob dist/plots/*.json | sort | each { |f| $"\"($f | path parse | get stem)\": (open --raw $f)" } | str join ",")
    let icons = (["stroked" "material" "bold" "symbols"] | each { |n|
        let body = (open --raw $"dist/icons-design/($n).json")
        $"\"($n)\": ($body)"
    } | str join ",")
    let surfaces = (glob dist/surfaces/*.json | sort | each { |f|
        let body = (open --raw $f)
        $"\"($f | path parse | get stem)\": ($body)"
    } | str join ",")
    let shaders = (glob dist/shaders/shaders-*.json | sort | each { |f|
        let body = (open --raw $f)
        $"\"($f | path parse | get stem | str replace 'shaders-' '')\": ($body)"
    } | str join ",")
    let js = $"const FONT_SYSTEM = ($font_system | to json --raw);\nconst SHADERS_BY = {($shaders)};\nconst SURFACES = {($surfaces)};\nconst ICONS = {($icons)};\nconst CATALOG = (open --raw dist/design/components.json);\nconst MOTION = (open --raw dist/design/motion.json);\nconst PLOTS = {($plots)};\n(open --raw scripts/design/build.js)"
    print ($js | ^bunx @open-pencil/cli eval $fig --stdin --write)
    let checks = [loading segmented kbd text-tag badge alert chip avatar switch checkbox slider progress radio tab input card snackbar toast dialog select menu lists button fields fabs toolbars navbars pickers data widgets overlays table-tree popup-sheets steps-pagination date-time-pickers range-drop-stepper overlay-menus loading-static widgets-static content-indicators time-readouts layout-containers picker-composites theme-selectors carousel-dialog-tap composed-calendars carousel-static image-markdown-static menubar-selectoption sheet-layout appbar-layout split-fab-menu tabs-theme-bar-layout adaptive-shell-snap selection-track tree-event-previews stat-loading-previews command-search-layout clock-knob-static type-icon-previews compact-aliases axis-effects-static dialog-column-previews effect-contract-previews nav-item-idle stopped-variant-previews components-text-input select-option-states adaptive-shell-narrow timeline-statuses file-drop-states button-sizes]
    let jobs = ($checks | each { |check| {name: $check, path: $"scripts/design/check-($check).js", prefix: ""} })
    let jobs = (if $font_system != "" {
        $jobs | append {name: "font", path: "scripts/design/check-fonts.js", prefix: $"const FONT_SYSTEM = ($font_system | to json --raw);\n"}
    } else { $jobs })
    run-fixture-checks $jobs { |job|
        let script = $"($job.prefix)(open --raw $job.path)"
        do { $script | ^bunx @open-pencil/cli eval $fig --stdin } | complete
    }
    mkdir ($out | path expand | path dirname)
    let copied = (try { cp $fig $out; true } catch { false })
    if not $copied or (ls $out | get 0.size) != (ls $fig | get 0.size) { error make { msg: $"could not write ($out); the working copy is kept at ($tmp)" } }
    # The working copy (about 20 MB) is removed only after a good build; a failed build keeps it to inspect.
    rm -rf $tmp
    print $"wrote ($out)"
}

# Flatten one token group to rows { name, value }.
def rows [group: record, prefix: string = ""]: nothing -> list<record> {
    $group | transpose name tok | each { |r|
        let path = (if $prefix == "" { $r.name } else { $"($prefix)/($r.name)" })
        if ("$value" in ($r.tok | columns)) {
            let v = $r.tok."$value"
            [{ name: $path, value: (if ($v | describe | str starts-with "record") { $v | to json --raw } else { $v | into string }) }]
        } else {
            rows $r.tok $path
        }
    } | flatten
}

def table-md [group: record]: nothing -> string {
    let r = (rows $group)
    if ($r | is-empty) { return "" }
    ["| token | value |", "| --- | --- |"] | append ($r | each { |x| $"| `($x.name)` | `($x.value)` |" }) | str join "\n"
}

# component name -> gpui source file (the reference implementation), one scan for all.
def gpui-sources []: nothing -> record {
    glob crates/dodai-gpui/src/**/*.rs | sort | each { |f|
        let rel = ($f | path relative-to (pwd))
        open --raw $f | lines | parse --regex '^pub (?:struct|enum|fn|type) (?<name>[A-Z][A-Za-z0-9]*)' | each { |m| { name: $m.name, file: $rel } }
    } | flatten
    | reduce --fold {} { |r, acc| if ($acc | get -o $r.name | is-empty) { $acc | insert $r.name $r.file } else { $acc } }
}

# Every chart of the gpui chart set (a `#[derive(IntoElement)]` struct), with its summary and source.
def gpui-charts []: nothing -> list<record> {
    glob crates/dodai-charts/src/gpui/*.rs | sort | each { |f|
        let rel = ($f | path relative-to (pwd))
        open --raw $f | parse --regex '(?<doc>(?:///[^\n]*\n)+)#\[derive\([^)]*IntoElement[^)]*\)\]\npub struct (?<name>\w+)'
            | each { |m| { name: $m.name, file: $rel, doc: ($m.doc | lines | first | str replace '/// ' '') } }
    } | flatten
}

# The public options of every type in a source text: `pub fn` of each inherent `impl`, with its
# first doc line and its parameters (`self` dropped). Record name -> list of { name, args, doc }.
# The first paragraph of a `///` block as one line.
def doc-text [block: string]: nothing -> string {
    if ($block | is-empty) { return "" }
    $block | lines | each { |l| $l | str replace --regex '^\s*/// ?' '' } | take while { |l| $l | is-not-empty } | str join " " | str trim
}

def api-of [text: string]: nothing -> record {
    $text | parse --regex '(?s)\nimpl(?:<[^>]*>)? (?<name>\$?\w+)(?:<[^>]*>)? \{\n(?<body>.*?)\n\}\n'
    | each { |blk|
        let real = ($blk.body | parse --regex '(?ms)^((?:    ///[^\n]*\n)*)(?:    #\[[^\n]*\n)*    pub fn (?<fname>[a-z]\w*)[^(]*\((?<args>.*?)\)\s*(?:->[^{;]*)?\s*(?:where[^{]*)?\{' | each { |m|
            let doc = (doc-text $m.capture0)
            let args = ($m.args | str replace --all --regex '\([^)]*\)' '' | split row ',' | each { |a| $a | str trim } | where { |a| ($a | is-not-empty) and ($a !~ '^&?(mut )?self') } | each { |a| $a | split row ':' | first | str trim } | str join ', ')
            let types = ($m.args | str replace --all --regex '\([^)]*\)' '' | split row ',' | each { |a| $a | str trim } | where { |a| ($a | is-not-empty) and ($a !~ '^&?(mut )?self') } | each { |a| $a | split row ':' | skip 1 | str join ':' | str trim } | str join ', ')
            let evt = ($m.args | parse --regex 'Fn(?:Mut)?\(&?(?:mut )?(?<t>[^,)]+)' | get -o 0.t | default '' | str trim)
            { name: $m.fname, args: $args, types: $types, evt: $evt, doc: $doc, at: ($blk.body | str index-of $m.fname) }
        })
        let macros = ($blk.body | parse --regex '(?m)^\s*(?:\w+::)*(?:setter|callback)!\(\n((?:\s*///[^\n]*\n)+)\s*(?<fname>[a-z]\w*)(?:,\s*(?:\w+:\s*)?(?<ty>[^\n)]*))?' | each { |m|
            { name: $m.fname, args: (if ($m.ty | is-empty) { "" } else { "v" }), types: ($m.ty | default '' | str trim), evt: ($m.ty | default '' | str trim), doc: (doc-text $m.capture0), at: 0 }
        })
        let fns = ($real | append $macros | select name args types evt doc)
        { name: $blk.name, fns: $fns }
    }
    | where { $in.fns | is-not-empty }
    | append ($text | parse --regex '(?s)\n        impl \$name \{\n(?<body>.*?)\n        \}\n' | each { |blk| { name: '$name', fns: (
        $blk.body | parse --regex '(?ms)^((?:            ///[^\n]*\n)*)            pub fn (?<fname>[a-z]\w*)[^(]*\((?<args>.*?)\)\s*(?:->[^{;]*)?\{' | each { |m|
            { name: $m.fname, types: ($m.args | str replace --all --regex '\([^)]*\)' '' | split row ',' | each { |a| $a | str trim } | where { |a| ($a | is-not-empty) and ($a !~ '^&?(mut )?self') } | each { |a| $a | split row ':' | skip 1 | str join ':' | str trim } | str join ', '), evt: ($m.args | parse --regex 'Fn(?:Mut)?\(&?(?:mut )?(?<t>[^,)]+)' | get -o 0.t | default '' | str trim), args: ($m.args | split row ',' | each { |a| $a | str trim } | where { |a| ($a | is-not-empty) and ($a !~ '^&?(mut )?self') } | each { |a| $a | split row ':' | first | str trim } | str join ', '), doc: (doc-text $m.capture0) }
        }) } })
    | append ($text | parse --regex 'chart_cfg!\((?<name>[A-Z]\w*)\)' | each { |m| { name: $m.name, fns: [
        { name: "height", args: "h", types: "f32", evt: "", doc: "Chart height in px." }
        { name: "title", args: "t", types: "text", evt: "", doc: "Title above the chart." }
        { name: "format", args: "f", types: "text", evt: "", doc: "Custom number formatter for labels and tooltips." }
    ] } })
    | reduce --fold {} { |r, acc| $acc | upsert $r.name (($acc | get -o $r.name | default []) | append $r.fns) }
}

# Options of every gpui component and chart, keyed by type name.
def gpui-api []: nothing -> record {
    (glob crates/dodai-gpui/src/**/*.rs) | append (glob crates/dodai-charts/src/gpui/*.rs) | sort | each { |f| api-of (open --raw $f) }
    | reduce --fold {} { |r, acc| $acc | merge $r }
    | do { |a| let m = ($a | get -o '$name' | default []); $a | upsert Toggle ($m | append ($a | get -o Toggle | default [])) | upsert Checkbox ($m | append ($a | get -o Checkbox | default [])) | upsert Radio ($m | append ($a | get -o Radio | default [])) | reject -o '$name' } $in
}

# A doc line in the spec's words: no intra-doc links, paths, or `cx` plumbing.
def clean-doc [d: string]: nothing -> string {
    $d | str replace --all --regex '\[`([^`\]]*)`\]\([^)]*\)' '`$1`'
    | str replace --all --regex '\[`([^`\]]*)`\]' '$1'
    | str replace --all '|' '/'
    | str replace --all --regex '`?\b[A-Z]\w*::on_(\w+)`?' '`$1`'
    | str replace --all --regex '`?\b(?:[A-Za-z_]\w*::)+(\w+)(?:\([^)]*\))?`?' '`$1`'
    | str replace --all --regex '`?cx\.new\(/cx/ ([^`]*)`?' '`$1`'
    | str replace --all '(`' ' (`'
    | str replace --all --regex ' +' ' '
}

# A Rust parameter type in the spec's own words.
def ty-word [t: string]: nothing -> string {
    let t = ($t | str trim | str replace --all --regex '\b[a-z_]+::' '' | str replace --regex '^&(mut )?' '' | str replace --regex '^impl Into<(.*)>$' '$1' | str replace --regex '^Option<(.*)>$' '$1' | str replace --regex "^'static " '')
    if ($t | is-empty) { return "" }
    if ($t =~ '^impl Fn|^Box<dyn|^Rc<|^Arc<') { return "" }
    if ($t =~ '^(Vec|impl IntoIterator|\[)') {
        let inner = ($t | parse --regex '(?:Vec<|Item = |\[)(?<i>[^>\];]+)' | get -o 0.i | default 'item')
        return $"list of (ty-word $inner)"
    }
    let words = {Motion: "motion", SelectionMotion: "selection animation", IconName: "icon", ButtonVariant: "button variant", ChartGlow: "glow", NavigationItem: "item", DodaiTheme: "theme"}
    if ($t in ($words | columns)) { return ($words | get $t) }
    if ($t =~ '^[A-Z]$') { "text" } else if ($t in ["bool"]) { "flag" } else if ($t =~ '^(SharedString|String|str|char)$') { "text" } else if ($t =~ '^(usize|isize|u8|u16|u32|u64|i8|i16|i32|i64)$') { "integer" } else if ($t =~ '^(f32|f64|Pixels|Px|px|Rems)$') { "number" } else if ($t =~ '^(Hsla|Rgba|Rgb|Color)$') { "colour" } else if ($t =~ '^(Window|App|Context<.*>|Self|ClickEvent)$') { "" } else { $t | str replace --regex '<.*$' '' }
}

# gpui plumbing that is no part of the public, toolkit-agnostic surface.
def internal-fn [f: record]: nothing -> bool {
    ($f.name in ["view" "element_id" "id" "refine" "child" "build" "control_state" "answering_input" "here" "named" "sub" "is_interactive" "focus_fn"]) or ($f.name | str starts-with "set_") or ($f.name | str starts-with "with_") or ($f.args | split row ', ' | any { |a| $a in ["cx" "window"] })
}

# "### Name" blocks listing the options of the given names.
def api-md [names: list<string>, api: record]: nothing -> list<string> {
    $names | each { |n|
        let fns = ($api | get -o $n | default [])
        if ($fns | is-empty) { [] } else {
            let ctor = ($fns | where name == "new" | get -o 0)
            let props = ($fns | where name != "new" | where { |f| not (internal-fn $f) })
            let clean = { |d| clean-doc $d }
            [$"### ($n)" ""]
            | append (if ($ctor == null or ($ctor.args | split row ', ' | where { $in not-in ['id' 'cx' 'window'] } | is-empty)) { [] } else { [$"Content: ($ctor.args | split row ', ' | where { $in not-in ['id' 'cx' 'window'] } | each { |a| $'`($a)`' } | str join ', ')." ""] })
            | append (if ($props | is-empty) { [] } else {
                ["| property | kind | value | description |" "| --- | --- | --- | --- |"]
                | append ($props | each { |f|
                    let ev = ($f.name | str starts-with "on_")
                    let name = if $ev { $f.name | str replace "on_" "" } else { $f.name }
                    let val = if $ev { let w = (ty-word ($f.evt | default '')); if ($w | is-empty) { "—" } else { $w } } else if ($f.args | is-empty) { "flag" } else { let w = ($f.types | default '' | split row ', ' | each { |t| ty-word $t } | where { $in | is-not-empty } | str join ', '); if ($w | is-empty) { $f.args } else { $w } }
                    $"| `($name)` | (if $ev { 'event' } else { 'property' }) | ($val) | (do $clean $f.doc) |"
                })
                | append ""
            })
        }
    } | flatten
}

# The icon pack a design draws (what `dodai-icons` resolves for its `Look::icons`).
def icon-pack [system: string]: nothing -> string {
    match $system {
        "cyberpunk" => "Stroked (hand-drawn, curve-free)"
        "neobrutalism" => "Bold (Phosphor bold)"
        "swiss" => "Stroked (hand-drawn, curve-free)"
        _ => "Material Symbols"
    }
}

# The Material 3 pages the Material design follows (docs/m3/refs.toml, kept current by scripts/m3.nu).
def m3-section [system: string]: nothing -> list<string> {
    if $system != "material" { return [] }
    let table = (nu scripts/m3.nu spec)
    ["## Material 3 reference" "" "Where this design follows the Material 3 spec (m3.material.io). `nu scripts/m3.nu check` tells when a page changed." "" $table ""]
}

def spec-md [system: string, base: record, themes: list<string>]: nothing -> string {
    let comps = (open dist/design/components.json)
    let src = (gpui-sources)
    let charts = (gpui-charts)
    let motion = (open dist/design/motion.json)
    let behaviour = ($comps.components | where behaviour)
    let groups = [
        [color "Colour roles (default theme)"] [font Typography] [space Spacing] [shape Shape] [effect Effects]
        [motion Motion] [surface "Surface treatments"] [size "Control sizes"] [look "Look switches"] [nav Navigation]
        [tab "Tab state paints"]
    ]
    let sections = ($groups | each { |g|
        if ($base | get -o $g.0 | is-empty) { "" } else { $"## ($g.1)\n\n(table-md ($base | get $g.0))\n" }
    })
    let kits = ($base.kit | columns | each { |c| $c | split row '-' | first } | uniq)
    let btn = ($base.button | columns | each { |c| $c | str replace -r '-(bg|fg|border)$' '' } | uniq)
    [
        $"# (($system | str capitalize)) design system"
        ""
        $"Generated by `nu scripts/design.nu spec` from `dist/design/($system)/` and the component catalog. Toolkit-agnostic: components are described by content, properties and events; the reference implementation sources are listed in the appendix. Do not edit by hand."
        ""
        $"Themes \(modes): ($themes | each { |t| $'`($t)`' } | str join ', ')."
        ""
        ...$sections
        ...(m3-section $system)
        $"## Button \(($btn | length) variant/state looks\)\n\n($btn | each { |b| $'`($b)`' } | str join ', ')\n"
        $"## Surface families \(Kit, ($kits | length)\)\n\n($kits | each { |b| $'`($b)`' } | str join ', ')\n"
        $"## Charts \(($charts | length) \)\n"
        "Series colours are the `color/series/*` roles; plot sizes come from the `size/chart-*` tokens. The design file draws every chart of the showcase on the `<system> / Charts` page from the showcase model's plots (`just design`)."
        ""
        "Rules every toolkit follows (the shared scene in `dodai-charts`, gpui's painters):"
        ""
        "* Gridlines take the design's chart style: colour, width and dashed or solid, on every chart."
        "* Bars, waterfall steps and treemap cells take the design's cut corner when it has one."
        "* The first series is the primary colour, the rest follow `color/series/*`; marks with no series (sparklines, the calendar, the control chart, KPI trends, error bars) use the primary colour."
        "* With patterns on, the second series and on are hatched (slash, backslash, cross) and dashed."
        "* A glowing design lights strokes wider than a hairline. An area fills at the style's `area_alpha`."
        "* Monochrome swaps the series for a grey ramp, for print and colour-blind reading."
        ""
        "| chart | summary |"
        "| --- | --- |"
        ...($charts | each { |c| $"| ($c.name) | (clean-doc $c.doc) |" })
        ""
        "## Design file pages\n"
        $"The `dist/design/dodai.fig` collection `($system)` has one mode per theme. Pages are named `<System> / <Page>`:\n"
        "| page | what it draws |"
        "| --- | --- |"
        "| Foundations | colour roles, type scale, spacing, radius and the design's shape |"
        "| Button | every variant and state |"
        "| Surfaces | one component set per Kit family |"
        "| Controls | Switch, Checkbox, Radio, Slider, Progress, Input, Tab |"
        "| Feedback | Badge, Alert, Chip, Card, Avatar, Snackbar, Dialog |"
        "| Components | the other showcase components and the hover, focus, error and disabled states |"
        "| Charts | every chart of the showcase model |"
        $"| Icons | every icon of the ((icon-pack $system)) pack |"
        "| Symbols | the dashboard symbol groups |"
        "| Surfaces & glass | the design's frosted glass, the Solid / Clear / Frosted choice, and the textures and effects it owns |"
        "| Shaders | a thumbnail of every shader of the catalogue |"
        "| Motion | the duration scale, every easing curve, every entry effect and the overscroll feels |"
        "| Behaviour | the components that draw nothing themselves: what each does |"
        ""
        $"## Motion\n\nThe duration scale in ms: ($motion.durations | each { |d| [$d.name ' ' ($d.ms | into string)] | str join '' | $"`($in)`" } | str join ', ').\n"
        "| easing | group | css |"
        "| --- | --- | --- |"
        ...($motion.easings | each { |e| $"| `($e.name)` | ($e.group) | `($e.css | str substring 0..60)` |" })
        ""
        $"Entry effects: ($motion.entries | get name | str join ', '). Overscroll feels: ($motion.overscroll | each { |f| [$f.name ': max ' ($f.max | into string) ' px, stiffness ' ($f.stiffness | into string) ', damping ' ($f.damping | into string)] | str join '' } | str join '; '). The design file draws all of them on the `<System> / Motion` page."
        ""
        $"## Behaviour \(($behaviour | length) components with no visual\)\n"
        "| component | what it does | toolkits |"
        "| --- | --- | --- |"
        ...($behaviour | each { |c| $"| ($c.name) | (clean-doc $c.doc) | ($c.toolkits | str join ', ') |" })
        ""
        $"## Properties \(what each component and chart accepts\)\n"
        "Content is what a component is built from; a property sets how it looks or behaves; an event reports a user action. A toolkit conforms when it accepts the same properties and fires the same events."
        ""
        ...(api-md ($comps.components | get name | append ($charts | get name)) (gpui-api))
        $"## Components \(($comps.components | length)\)\n"
        "| component | summary | toolkits |"
        "| --- | --- | --- |"
        ...($comps.components | each { |c| $"| ($c.name) | (clean-doc $c.doc) | ($c.toolkits | str join ', ') |" })
        ""
        "## Appendix: reference implementation (gpui)\n"
        "| component | source |"
        "| --- | --- |"
        ...($comps.components | each { |c| $"| ($c.name) | `($src | get -o $c.name | default '-')` |" })
        ...($charts | each { |c| $"| ($c.name) | `($c.file)` |" })
    ] | str join "\n"
}

# Canonical property and event names of a component (the spec's vocabulary): gpui's builder
# methods with `on_` stripped for events, `new` excluded.
def canon-names [fns: list<record>]: nothing -> list<string> {
    $fns | where name != "new" | get name | each { |n| if ($n | str starts-with "on_") { $n | str replace "on_" "" } else { $n } } | uniq
}

# How well a toolkit follows the spec's names: per component, the canonical properties it does
# not expose under the same name. `nu scripts/design.nu conform bevy`
# Setters a toolkit has beyond the spec on purpose, each for a reason the reference does not share:
# state the reference keeps in a gpui entity (`selected`, `open`, `checked`), runtime plumbing of
# an ECS or a page (`drain`, getters of `Follow`, `DodaiTheme` cycling), a slot for nested
# markup (`child`, `action`), or a toolkit type (`source`: a loaded `Handle`). Anything else
# in `conform --extra` is a naming bug.
def toolkit-only [toolkit: string]: nothing -> record {
    match $toolkit {
        "bevy" => {
            Column: [weight], Combobox: [placeholder], DialogCard: [message]
            DodaiTheme: [with_switcher cycle_next cycle_prev select select_family select_mode select_index set_theme set_glow_intensity glow_intensity]
            Feed: [drain], Follow: [response_value is_answering_input is_self_moving is_animated]
            HoverCard: [title], IconBadge: [tone], Image: [source], InputBox: [prefix suffix]
            Live: [samples], LoadingIndicator: [size], ModalDrawer: [headline selected]
            NavigationBar: [selected], NavigationDrawer: [selected], NavigationRail: [selected]
            RangeSlider: [disabled], SearchView: [placeholder], SelectOption: [selected index]
            SelectionTrack: [selected marker], SplitButton: [items]
            TreeItem: [branch selected select_path count], PieChart: [popup selected], Sparkline: [needles]
        }
        "topcoat" => {
            BottomAppBar: [action], BottomSheet: [child], Card: [child], Checkbox: [checked]
            DataTable: [selected], Dialog: [child], DialogCard: [dismiss child], FabMenu: [open toggle]
            FullScreenDialog: [child], LoadingIndicator: [size], NavigationDrawer: [modal]
            Panel: [child], Radio: [group checked], SideSheet: [non_modal child]
            Stopwatch: [elapsed_ms laps], Timer: [remaining_ms], Toggle: [checked variant]
            Toolbar: [action], TreeItem: [selected children], PieChart: [popup selected select], Sparkline: [needles]
        }
        _ => ({})
    }
}

def "main conform" [toolkit: string, --list, --extra] {
    let ref = (gpui-api)
    # Bevy is message-based: its events are the variants of `ControlKind` (docs/NAMING.md).
    let messages = if $toolkit == "bevy" { ["click", "toggle", "select", "close", "add", "change", "sort"] } else { [] }
    # Events a bevy component really sends, beyond the shared ones above.
    let sends = if $toolkit == "bevy" { {Menu: ["select_sub"], ResponsiveShell: ["collapse"], Timer: ["finish"], AxisGizmo: ["home" "drag"], OtpInput: ["complete"], CommandPalette: ["run" "dismiss"], TextInput: ["submit"], DatePicker: ["month"], DateTimePicker: ["month" "date" "time"], DateTimeRangePicker: ["month" "start_time" "end_time"], Carousel: ["select"], Banner: ["dismiss"], BottomSheet: ["dismiss"], Dialog: ["dismiss"], FullScreenDialog: ["dismiss"], ModalDrawer: ["dismiss"], SideSheet: ["dismiss"], TagField: ["remove"]} } else { {} }
    let src = (glob $"crates/dodai-($toolkit)/src/**/*.rs" | sort | each { |f| open --raw $f } | str join "\n")
    let have = (api-of $src | do { |a| let m = ($a | get -o '$name' | default []); $a | upsert Toggle (($a | get -o Toggle | default []) | append $m) | upsert Checkbox (($a | get -o Checkbox | default []) | append $m) | upsert Radio (($a | get -o Radio | default []) | append $m) | reject -o '$name' } $in)
    let comps = (open dist/design/components.json | get components | where { |c| $toolkit in $c.toolkits })
    # Charts are not in the catalog: every toolkit is held to every chart of the gpui set.
    let charts = if $toolkit == "gpui" { [] } else { gpui-charts | get name | each { |n| { name: $n } } }
    let rows = ($comps | append $charts | each { |c|
        let want = (canon-names ($ref | get -o $c.name | default [] | where { |f| not (internal-fn $f) }))
        let got = (canon-names ($have | get -o $c.name | default []))
        let events = ($ref | get -o $c.name | default [] | get name | where { $in | str starts-with "on_" } | each { str replace "on_" "" })
        let extra = ($sends | get -o $c.name | default [])
        let missing = ($want | where { |w| ($w not-in $got) and (not ($w in $events and ($w in $messages or $w in $extra))) })
        { component: $c.name, spec: ($want | length), matched: (($want | length) - ($missing | length)), missing: $missing }
    } | where spec > 0)
    if $extra {
        # The other direction: public setters the toolkit has that the spec does not list.
        let skip = ["new" "bundle" "spawn" "html" "build" "render" "default" "from" "into" "len" "is_empty" "get" "values" "text" "clone"]
        let rows = ($comps | append $charts | each { |c|
            let fns = ($ref | get -o $c.name | default [])
            # The reference constructor's arguments are Content: a toolkit may also set them by name.
            let content = ($fns | where name == "new" | each { |f| $f.args | split row ', ' } | flatten)
            let want = (canon-names $fns | append $content)
            let kept = (toolkit-only $toolkit | get -o $c.name | default [])
            let got = (canon-names ($have | get -o $c.name | default []) | where { $in not-in $want and $in not-in $skip and $in not-in $kept })
            { component: $c.name, extra: $got }
        } | where { $in.extra | is-not-empty })
        for r in $rows { print $"($r.component): ($r.extra | str join ', ')" }
        print $"($toolkit): ($rows | get extra | flatten | length) extra properties across ($rows | length) components"
        return
    }
    let total = ($rows | get spec | math sum)
    let ok = ($rows | get matched | math sum)
    if $list { $rows | where { $in.missing | is-not-empty } | each { |r| print $"($r.component): ($r.missing | str join ', ')" } }
    print $"($toolkit): ($ok)/($total) canonical properties match by name across ($rows | length) components"
}

def spec-files []: nothing -> list<record> {
    ls dist/design | where type == dir | where { ($in.name | path basename) != "spec" } | sort-by name | each { |entry|
        let system = ($entry.name | path basename)
        let files = (glob $"($entry.name | path expand)/*.tokens.json" | sort)
        let themes = ($files | each { |f| $f | path basename | str replace '.tokens.json' '' })
        let base = (open $"dist/design/($system)/($system).tokens.json")
        { path: $"dist/design/spec/($system).md", text: (spec-md $system $base $themes), system: $system, base: $base }
    }
}

def "main spec" [] {
    mkdir dist/design/spec
    for f in (spec-files) { $f.text | save --force $f.path; print $"wrote ($f.path)" }
}

# Compare variable identities, not only counts: a missing token and an extra one can cancel out.
# Use the same CLI as `build`, not a potentially incompatible global openpencil binary.
def "main verify" [--fig: string = "dist/design/dodai.fig"] {
    let want = (spec-files | each { |f| token-paths $f.base | each { |name| $"($f.system)/($name)" } } | flatten)
    if ($want | is-empty) { error make { msg: "no design tokens found" } }
    let result = (do { ^bunx @open-pencil/cli variables $fig --json } | complete)
    if $result.exit_code != 0 {
        error make { msg: $"could not read variables from ($fig): ($result.stderr)" }
    }
    let doc = ($result.stdout | from json)
    let got = ($doc.variables | each { |variable|
        let collection = ($doc.collections | where id == $variable.collectionId)
        if ($collection | length) != 1 {
            error make { msg: $"($variable.name): unknown or duplicate collection id ($variable.collectionId)" }
        }
        $"($collection.0.name)/($variable.name)"
    })
    let diff = (variable-differences $want $got)
    if (($diff.missing | is-not-empty) or ($diff.extra | is-not-empty) or ($diff.duplicates | is-not-empty)) {
        error make { msg: $"($fig) variable identities differ: ($diff | to json --raw). Run `just design`." }
    }
    print $"design file: ($got | length) variable identities match the token files"
}

def main [] {
    print "usage: nu scripts/design.nu catalog | build | spec | verify | check"
}
