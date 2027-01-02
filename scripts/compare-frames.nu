#!/usr/bin/env nu
# Compares the gpui components with the design file's frames, by numbers.
#
#   nu scripts/compare-frames.nu [--design material] [--max-blocks 100]
#   nu scripts/compare-frames.nu --design material --targets-json scripts/design/material-pilot-targets.json
# The pilot needs matching gpui frame entries; it does not add them.
#
# Runs `examples/frames` (a grid of components in one window, theme = the design), screenshots its
# window, exports the design file's component frames of the same names, crops the screenshot to the
# size of each frame and reports additional pixels in the cell (see `dodai-diff`). macOS only: needs a
# screen and Screen Recording permission. Output and differences go to `dist/compare/<design>`.
use lib/design_verify.nu [capture-scale component-page selected-frame-ids selected-frame-manifest]

# Enumerate all visible windows of the expected owner rather than choosing the first.
# Like window-id.js this uses WINDOW_OWNER, which defaults to the frames executable name.
def frame-window-ids [owner_pid: int]: nothing -> list<int> {
    let js = '
ObjC.import("CoreGraphics"); ObjC.import("Foundation");
const owner = $.NSProcessInfo.processInfo.environment.objectForKey("WINDOW_OWNER");
const name = (owner && ObjC.unwrap(owner)) || "frames";
const windows = ObjC.deepUnwrap(ObjC.castRefToObject($.CGWindowListCopyWindowInfo(1, 0)));
JSON.stringify(windows.filter(w => w.kCGWindowOwnerName === name)
    .map(w => ({ id: w.kCGWindowNumber, pid: w.kCGWindowOwnerPID })));
'
    let lookup = (do { ^osascript -l JavaScript -e $js } | complete)
    if $lookup.exit_code != 0 { error make { msg: $"frame window lookup failed: ($lookup.stderr | str trim)" } }
    let windows = (try { $lookup.stdout | from json } catch { error make { msg: 'invalid frame window lookup response' } })
    let kind = ($windows | describe)
    if not ((($kind | str starts-with 'list') or ($kind | str starts-with 'table')) and ($windows | all {|window|
        let id = ($window | get -o id)
        let pid = ($window | get -o pid)
        ($id | describe) == 'int' and $id > 0 and ($pid | describe) == 'int' and $pid > 0
    })) {
        error make { msg: 'invalid frame window lookup response' }
    }
    if ($windows | length) > 1 { error make { msg: 'multiple frames windows found; close the others before capture' } }
    if not ($windows | is-empty) and $windows.0.pid != $owner_pid {
        error make { msg: 'frames window does not belong to the launched process' }
    }
    $windows | each {|window| $window.id }
}

def main [
    --design: string = "material"
    --fig: string = "dist/design/dodai.fig" # alternate design file, e.g. a theme-font build
    --max-blocks: float = 100.0
    --wait: duration = 30sec
    --targets-json: string = "" # JSON object: grid name -> exact [page, ..., node] path
    --probe # self-test: magenta squares at the cell origins, checks the crop alignment only
    --fail-overflow # fail if pixels extend beyond the design frame (including shadows/glow)
] {
    let page = (component-page $design) # validate before deriving or removing the output path
    if $wait < 1sec { error make { msg: "wait must be at least one second" } }
    let out = $"dist/compare/($design)"
    let fig = ($fig | path expand --strict)
    let output_prefix = $"($out | path expand)/"
    if ($fig | str starts-with $output_prefix) { error make { msg: "design file must not be inside the comparison output directory" } }
    let target_literal = if $targets_json == "" { "null" } else {
        let target_path = ($targets_json | path expand --strict)
        if ($target_path | str starts-with $output_prefix) { error make { msg: "target file must not be inside the comparison output directory" } }
        open --raw $target_path | to json --raw
    }
    # Resolve before clearing previous output, including when a target is missing or ambiguous.
    # The default remains the direct Components-page lookup. Explicit targets are exact paths
    # beginning at the page, e.g. Button -> ["Material / Button", "Button", "Variant=primary, State=idle"].
    let resolved = (open --raw scripts/design/frame-ids.js | str replace --all "PAGE" $page
        | str replace '/*TARGETS*/null' $target_literal
        | bunx @open-pencil/cli eval $fig --stdin | from json)
    let ids = if $targets_json == "" { $resolved } else { selected-frame-ids $resolved }
    let pilot = if $design == 'material' and $targets_json != "" {
        let requested = ($target_literal | from json | from json)
        let material = (open scripts/design/material-pilot-targets.json)
        let progressbar = (open scripts/design/material-progressbar-targets.json)
        let iconbutton = (open scripts/design/material-iconbutton-targets.json)
        let divider = (open scripts/design/material-divider-targets.json)
        if $requested == $material { 'material' } else if $requested == $progressbar { 'material-progressbar' } else if $requested == $iconbutton { 'material-iconbutton' } else if $requested == $divider { 'material-divider' } else { null }
    } else { null }
    rm -rf $out
    mkdir $"($out)/design" $"($out)/diff"
    let manifest = $"($out)/manifest.tsv"
    $ids | items {|k, v| $"($k)\t($v.w)\t($v.h)" } | str join "\n" | save --force $"($out)/sizes.tsv"
    cargo build -q -p dodai-showcase --example frames
    let theme = $design
    let handshake = (mktemp --directory)
    let pid_file = ($handshake | path join 'frames.pid')
    let job = (with-env {
        DODAI_THEME: $theme
        DODAI_SIZES: $"($out)/sizes.tsv"
        DODAI_PROBE: (if $probe { "1" } else { null })
        DODAI_FRAME_PILOT: $pilot
    } {
        job spawn {
            # exec preserves the shell PID; rename publishes it only after the complete write.
            ^sh -c 'printf "%s\n" "$$" > "$1.tmp" && mv "$1.tmp" "$1" && exec target/debug/examples/frames' -- $pid_file
            | save --force $manifest
        }
    })
    # Always terminate our own process on errors as well as success. Do not pkill other frame runs.
    let manifest_text = try {
        # Poll for the window; its manifest is printed before the window is opened.
        mut wid = ""
        mut owner_pid = 0
        for _ in 1..($wait / 1sec | into int) {
            sleep 1sec
            if not ($pid_file | path exists) { continue }
            $owner_pid = (try { open --raw $pid_file | str trim | into int } catch { 0 })
            if $owner_pid <= 0 { error make { msg: 'invalid frames process PID' } }
            let matches = (frame-window-ids $owner_pid)
            if not ($matches | is-empty) { $wid = ($matches | first | into string); sleep 2sec; break }
        }
        if $owner_pid == 0 { error make { msg: 'frames process did not publish its PID' } }
        if $wid == "" { error make { msg: "no window (Screen Recording permission?)" } }
        let text = (open $manifest --raw)
        if $targets_json != "" {
            # Missing/duplicate gpui entries must fail before capture, not after a screenshot.
            selected-frame-manifest $ids $text | save --force $"($out)/selected-manifest.tsv"
        }
        # Recheck after the startup delay and manifest validation, immediately before capture.
        let current = (frame-window-ids $owner_pid)
        if ($current | length) != 1 or ($current | first | into string) != $wid {
            error make { msg: 'frames window disappeared or changed before capture' }
        }
        ^screencapture -x -o -l $wid $"($out)/shot.png"
        # Convert the screenshot's display profile to sRGB for token comparisons.
        ^magick $"($out)/shot.png" -profile "/System/Library/ColorSync/Profiles/sRGB Profile.icc" $"($out)/shot.png"
        $text
    } finally {
        try { job kill $job }
        rm -rf $handshake
    }
    let grid_manifest = if $targets_json == "" { $manifest } else { $"($out)/selected-manifest.tsv" }
    let win = ($manifest_text | lines | first | split row "\t")
    let dims = (cargo run -q -p dodai-diff -- size $"($out)/shot.png" | split row " " | each { into float })
    let shot_w = $dims.0
    let shot_h = $dims.1
    let scale = (capture-scale $shot_w ($win.1 | into float))
    let top = ($shot_h / $scale - ($win.2 | into float))
    if $probe {
        cargo run -q -p dodai-diff -- probe $"($out)/shot.png" $grid_manifest --scale ($scale | into string) --top $top
        return
    }
    for l in (open $grid_manifest --raw | lines | skip 1) {
        let name = ($l | split row "\t" | first)
        let id = ($ids | get -o $name | get -o id)
        if $id != null {
            bunx @open-pencil/cli export $fig --node $id -f png --scale ($scale | into string) -o $"($out)/design/($name | str replace --all --regex '[/ ]' '_').png" | ignore
        }
    }
    let overflow_args = if $fail_overflow { ["--fail-overflow"] } else { [] }
    cargo run -q -p dodai-diff -- grid $"($out)/shot.png" $grid_manifest $"($out)/design" --scale ($scale | into string) --top $top --out $"($out)/diff" --max-blocks ($max_blocks | into string) ...$overflow_args
}
