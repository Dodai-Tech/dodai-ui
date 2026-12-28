#!/usr/bin/env nu
# Opt-in CLI smoke test. This file is deliberately not named test_*.nu.
# Usage: nu scripts/tests/smoke_design_diff.nu /absolute/path/to/current/dodai-diff
# Requires ImageMagick; it never invokes Cargo or a GUI. Its tiny synthetic images
# are retained in a fresh temporary directory for inspection, including on failure.

def checked [label: string, result: record] {
    if $result.exit_code != 0 {
        error make {msg: $"($label) failed \(exit ($result.exit_code)\): ($result.stderr)"}
    }
}

# Expected CLI failures use ExitCode::FAILURE (1); usage and input errors use 2.
# Require the diagnostic on its actual output stream and no unrelated stderr/stdout.
def expected-failure [label: string, result: record, stream: string, pattern: string] {
    let output = if $stream == 'stdout' { $result.stdout } else { $result.stderr }
    let other = if $stream == 'stdout' { $result.stderr } else { $result.stdout }
    if $result.exit_code != 1 or not (($other | str trim) | is-empty) or not ($output =~ $pattern) {
        error make {msg: $"($label): expected exit 1 and ($stream) matching '($pattern)'; exit=($result.exit_code), stdout=($result.stdout), stderr=($result.stderr)"}
    }
}

def main [binary: path # Explicit path to a dodai-diff binary built from the current revision.
] {
    let diff = ($binary | path expand --strict)
    if ($diff | path type) != 'file' { error make {msg: 'dodai-diff path must name a file'} }
    let dir = (mktemp --directory)
    print $"Synthetic images and manifests: ($dir)"
    mkdir $"($dir)/design"
    "window\t40\t40\nTag\t4\t5\t20\t20\n" | save $"($dir)/manifest.tsv"
    "window\t40\t40\nTag\t35\t5\t20\t20\n" | save $"($dir)/clipped.tsv"
    let manifest = $"($dir)/manifest.tsv"
    let clipped = $"($dir)/clipped.tsv"
    let design = $"($dir)/design"
    let probe = $"($dir)/probe.png"
    let shot = $"($dir)/shot.png"
    let mismatch = $"($dir)/mismatch.png"
    let overflow = $"($dir)/overflow.png"

    checked 'probe image' (do { ^magick -size 80x86 xc:white -fill magenta -draw 'rectangle 8,16 39,47' $"PNG24:($probe)" } | complete)
    checked 'design image' (do { ^magick -size 12x12 xc:black $"PNG24:($design)/Tag.png" } | complete)
    checked 'shot image' (do { ^magick -size 80x86 xc:white -fill black -draw 'rectangle 8,16 19,27' $"PNG24:($shot)" } | complete)
    # Change 36 of the 144 pixels inside the 12×12 crop; leave the outside untouched.
    checked 'mismatch image' (do { ^magick $shot -fill white -draw 'rectangle 8,16 13,21' $"PNG24:($mismatch)" } | complete)
    checked 'overflow image' (do { ^magick $shot -fill black -draw 'point 23,20' $"PNG24:($overflow)" } | complete)

    let good = (do { ^$diff probe $probe $manifest --scale 2 --top 3 } | complete)
    checked 'correct probe' $good
    if not ($good.stdout | lines | any {|line| $line == 'probe: 1 of 1 squares in place' }) {
        error make {msg: $"correct probe did not report one square: ($good.stdout)"}
    }
    let shifted = (do { ^$diff probe $probe $manifest --scale 2 --top 4 } | complete)
    expected-failure 'shifted probe' $shifted 'stdout' '(?m)^probe off: Tag at 4,5$'
    if not ($shifted.stdout | lines | any {|line| $line == 'probe: 0 of 1 squares in place' }) {
        error make {msg: $"shifted probe did not report zero squares: ($shifted.stdout)"}
    }

    let aligned = (do { ^$diff grid $shot $manifest $design --scale 2 --top 3 --max-blocks 0 --fail-overflow } | complete)
    checked 'aligned grid' $aligned
    if not ($aligned.stdout =~ '(?m)^\s*0\.00% px\s+0\.00% blocks\s+Tag\s+.*\soutside 0 px$') {
        error make {msg: $"aligned grid did not report an exact match and zero overflow: ($aligned.stdout)"}
    }
    # The same mismatch succeeds when no threshold is set, with overflow checking enabled.
    # Therefore the second command must fail specifically because of --max-blocks 0.
    let mismatch_pattern = '(?m)^\s*25\.00% px\s+25\.00% blocks\s+Tag\s+.*\soutside 0 px$'
    let unbounded = (do { ^$diff grid $mismatch $manifest $design --scale 2 --top 3 --fail-overflow } | complete)
    checked 'unbounded mismatch' $unbounded
    if not ($unbounded.stdout =~ $mismatch_pattern) or not ($unbounded.stderr | str trim | is-empty) {
        error make {msg: $"unbounded mismatch did not report the expected 25% differences and zero overflow: ($unbounded.stdout) ($unbounded.stderr)"}
    }
    let limited = (do { ^$diff grid $mismatch $manifest $design --scale 2 --top 3 --max-blocks 0 --fail-overflow } | complete)
    expected-failure 'block threshold' $limited 'stdout' $mismatch_pattern
    if $limited.stdout != $unbounded.stdout {
        error make {msg: 'thresholded and unbounded mismatch reports differ'}
    }
    expected-failure 'overflow' (do { ^$diff grid $overflow $manifest $design --scale 2 --top 3 --fail-overflow } | complete) 'stdout' '(?m)^\s*0\.00% px\s+0\.00% blocks\s+Tag\s+.*\soutside 1 px$'
    expected-failure 'clipped screenshot' (do { ^$diff grid $shot $clipped $design --scale 2 --top 3 } | complete) 'stderr' '^cell outside screenshot: Tag\s*$'

    # Synthetic 220×4-point bar at 2×: the crop has 3,520 pixels. One changed
    # pixel rounds to 0.03% pixels but stays below the block-mean tolerance.
    # The cell corner remains white; no background-sampling contamination is involved.
    let thin = $"($design)/ProgressBar.png"
    let thin_shot = $"($dir)/thin-shot.png"
    let thin_manifest = $"($dir)/thin-manifest.tsv"
    "window\t300\t50\nProgressBar\t4\t5\t260\t44\n" | save $thin_manifest
    checked 'thin design image' (do {
        ^magick -size 440x8 xc:white -fill '#6750a4' -draw 'rectangle 0,0 279,7' -fill '#e6e0e9' -draw 'rectangle 288,0 439,7' -fill '#6750a4' -draw 'rectangle 432,0 439,7' $"PNG24:($thin)"
    } | complete)
    checked 'thin shot image' (do {
        ^magick -size 600x106 xc:white $thin -geometry +8+16 -composite -fill black -draw 'point 8,16' $"PNG24:($thin_shot)"
    } | complete)
    let thin_result = (do { ^$diff grid $thin_shot $thin_manifest $design --scale 2 --top 3 --max-blocks 0 --fail-overflow } | complete)
    checked 'thin one pixel mismatch' $thin_result
    if not ($thin_result.stderr | str trim | is-empty) or not ($thin_result.stdout =~ '(?m)^\s*0\.03% px\s+0\.00% blocks\s+ProgressBar\s+.*\sbg #ffffff\s+outside 0 px$') {
        error make {msg: $"thin bar did not expose the expected one-pixel block blind spot with zero overflow: ($thin_result.stdout) ($thin_result.stderr)"}
    }
    print 'PASS: 2x scale and top offset, probe shift, exact crop, block threshold, thin one-pixel blind spot, overflow and clipped cell'
    print 'Synthetic inputs only: renderer fonts, capture permissions and visual parity were not checked.'
}
