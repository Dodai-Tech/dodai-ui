#!/usr/bin/env nu
# Compares the gpui components with the design file's frames, by numbers.
#
#   nu scripts/compare-frames.nu [--design material] [--max-blocks 100]
#
# Runs `examples/frames` (a grid of components in one window, theme = the design), screenshots its
# window, exports the design file's component frames of the same names, crops the screenshot to the
# size of each frame and reports additional pixels in the cell (see `dodai-diff`). macOS only: needs a
# screen and Screen Recording permission. Output and differences go to `dist/compare/<design>`.
use lib/design_verify.nu [capture-scale component-page]

def main [
    --design: string = "material"
    --fig: string = "dist/design/dodai.fig" # alternate design file, e.g. a theme-font build
    --max-blocks: float = 100.0
    --wait: duration = 30sec
    --probe # self-test: magenta squares at the cell origins, checks the crop alignment only
    --fail-overflow # fail if pixels extend beyond the design frame (including shadows/glow)
] {
    let out = $"dist/compare/($design)"
    let fig = ($fig | path expand --strict)
    let output_prefix = $"($out | path expand)/"
    if ($fig | str starts-with $output_prefix) { error make { msg: "design file must not be inside the comparison output directory" } }
    rm -rf $out
    mkdir $"($out)/design" $"($out)/diff"
    cargo build -q -p dodai-showcase --example frames
    let manifest = $"($out)/manifest.tsv"
    let page = (component-page $design)
    # the frames of the design's Components page, by name
    let ids = (open --raw scripts/design/frame-ids.js | str replace "PAGE" $page
        | bunx @open-pencil/cli eval $fig --stdin | from json)
    $ids | items {|k, v| $"($k)\t($v.w)\t($v.h)" } | str join "\n" | save --force $"($out)/sizes.tsv"
    let theme = $design
    let pid = (with-env { DODAI_THEME: $theme, DODAI_SIZES: $"($out)/sizes.tsv", DODAI_PROBE: (if $probe { "1" } else { null }) } { job spawn { ^target/debug/examples/frames | save --force $manifest } })
    # the window by its id: it is captured even when something covers it. It shows a few
    # seconds after the process starts, so poll for it (up to `--wait`) instead of sleeping.
    mut wid = ""
    for _ in 1..($wait / 1sec | into int) {
        sleep 1sec
        $wid = (^osascript -l JavaScript scripts/window-id.js | str trim)
        if $wid != "" { sleep 2sec; break }
    }
    if $wid == "" { error make { msg: "no window (Screen Recording permission?)" } }
    ^screencapture -x -o -l $wid $"($out)/shot.png"
    # the screenshot carries the display profile; convert to sRGB so colours equal the design tokens
    ^magick $"($out)/shot.png" -profile "/System/Library/ColorSync/Profiles/sRGB Profile.icc" $"($out)/shot.png"
    ^pkill -x frames | complete | ignore
    try { job kill $pid }
    let win = (open $manifest --raw | lines | first | split row "\t")
    let dims = (cargo run -q -p dodai-diff -- size $"($out)/shot.png" | split row " " | each { into float })
    let shot_w = $dims.0
    let shot_h = $dims.1
    let scale = (capture-scale $shot_w ($win.1 | into float))
    let top = ($shot_h / $scale - ($win.2 | into float))
    if $probe {
        cargo run -q -p dodai-diff -- probe $"($out)/shot.png" $manifest --scale ($scale | into string) --top $top
        return
    }
    for l in (open $manifest --raw | lines | skip 1) {
        let name = ($l | split row "\t" | first)
        let id = ($ids | get -o $name | get -o id)
        if $id != null {
            bunx @open-pencil/cli export $fig --node $id -f png --scale ($scale | into string) -o $"($out)/design/($name | str replace --all --regex '[/ ]' '_').png" | ignore
        }
    }
    let overflow_args = if $fail_overflow { ["--fail-overflow"] } else { [] }
    cargo run -q -p dodai-diff -- grid $"($out)/shot.png" $manifest $"($out)/design" --scale ($scale | into string) --top $top --out $"($out)/diff" --max-blocks ($max_blocks | into string) ...$overflow_args
}
