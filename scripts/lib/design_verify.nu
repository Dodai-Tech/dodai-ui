# Pure helpers for design-file verification and screenshot calibration.

# Component page names use the generator's title-cased id, not the public display title.
export def component-page [design: string]: nothing -> string {
    if $design not-in [cyberpunk dodai material neobrutalism swiss] {
        error make { msg: $"unknown design: ($design)" }
    }
    $"($design | str capitalize) / Components"
}

# macOS screenshots use an integer backing scale. Window dimensions can round by a pixel,
# making the raw width ratio slightly wrong across every cell in the grid.
export def capture-scale [shot_width: float, window_width: float]: nothing -> int {
    if $window_width <= 0 or $shot_width <= 0 { error make { msg: "invalid screenshot dimensions" } }
    let scale = ($shot_width / $window_width | math round | into int)
    if $scale < 1 or (($shot_width - $window_width * $scale) | math abs) > 4 {
        error make { msg: "screenshot width does not match the requested window at an integer scale" }
    }
    $scale
}

export def token-paths [node: record, prefix: string = ""]: nothing -> list<string> {
    $node | transpose name value | each { |entry|
        let path = (if $prefix == "" { $entry.name } else { $"($prefix)/($entry.name)" })
        if (($entry.value | describe | str starts-with "record") and ("$value" in ($entry.value | columns))) {
            [$path]
        } else if ($entry.value | describe | str starts-with "record") {
            token-paths $entry.value $path
        } else {
            []
        }
    } | flatten
}

export def variable-differences [expected: list<string>, actual: list<string>]: nothing -> record {
    let want = ($expected | uniq | sort)
    let got = ($actual | uniq | sort)
    {
        missing: ($want | where { $in not-in $got })
        extra: ($got | where { $in not-in $want })
        duplicates: ($actual | group-by {|name| $name } | transpose name entries | where { ($in.entries | length) > 1 } | get name | sort)
    }
}

# Explicit target resolution must fail closed even when OpenPencil eval exits successfully.
export def selected-frame-ids [result: record]: nothing -> record {
    if not (($result | get -o errors | describe) in ['list<string>' 'list<any>']) {
        error make { msg: 'invalid explicit frame selection response' }
    }
    if not ($result.errors | is-empty) { error make { msg: ($result.errors | str join '; ') } }
    let targets = ($result | get -o targets)
    if not (($targets | describe | str starts-with 'record') and not ($targets | is-empty)) {
        error make { msg: 'invalid explicit frame selection targets' }
    }
    for name in ($targets | columns) {
        let entry = ($targets | get $name)
        if not ($name =~ '^[A-Za-z0-9][A-Za-z0-9 _/-]*$') or not (($entry | describe | str starts-with 'record')) {
            error make { msg: "invalid explicit target entry" }
        }
        let id = ($entry | get -o id)
        let w = ($entry | get -o w)
        let h = ($entry | get -o h)
        if ($id | describe) != 'string' or ($id | is-empty) or ($w | describe) != 'int' or ($h | describe) != 'int' {
            error make { msg: "invalid explicit target id or dimensions" }
        }
        if $w <= 0 or $h <= 0 { error make { msg: "invalid explicit target id or dimensions" } }
    }
    $targets
}

# Match the finite, non-negative window-point values consumed by dodai-diff (f32).
def frame-point [field: string]: nothing -> float {
    let value = (try { $field | into float } catch { null })
    if $value == null or not ($value >= 0.0 and $value <= 3.402823466e38) {
        error make { msg: $"frame manifest: invalid coordinate or dimension: ($field)" }
    }
    $value
}

# Reject malformed geometry and missing/duplicate selected entries before capture.
export def selected-frame-manifest [ids: record, manifest: string]: nothing -> string {
    let lines = ($manifest | lines)
    let header = ($lines | first | default '' | split row "\t")
    if ($header | length) != 3 or $header.0 != 'window' {
        error make { msg: 'frame manifest: expected window, width and height in the header' }
    }
    if (frame-point $header.1) <= 0 or (frame-point $header.2) <= 0 {
        error make { msg: 'frame manifest: window dimensions must be positive' }
    }
    let rows = ($lines | skip 1 | each {|line| {name: ($line | split row "\t" | first), line: $line} })
    for name in ($ids | columns) {
        let matches = ($rows | where {|it| $it.name == $name })
        let count = ($matches | length)
        if $count != 1 { error make { msg: $"frame manifest: ($name) matched ($count) entries \(expected one\)" } }
        let fields = ($matches.0.line | split row "\t")
        if ($fields | length) != 5 {
            error make { msg: $"frame manifest: expected name, x, y, width and height for ($name)" }
        }
        frame-point $fields.1 | ignore
        frame-point $fields.2 | ignore
        let w = (frame-point $fields.3)
        let h = (frame-point $fields.4)
        if $w <= 0 or $h <= 0 {
            error make { msg: $"frame manifest: ($name) dimensions must be positive" }
        }
    }
    ([$lines.0] | append ($rows | where {|it| $it.name in ($ids | columns) } | get line) | str join "\n")
}
