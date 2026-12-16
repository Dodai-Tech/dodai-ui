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
