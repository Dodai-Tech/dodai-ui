# Pure helpers for workspace version handling (unit-tested in scripts/tests).

# Is `v` a semver string (MAJOR.MINOR.PATCH with optional pre-release)?
export def is-semver [v: string]: nothing -> bool {
    $v =~ '^\d+\.\d+\.\d+(-[a-zA-Z0-9.]+)?$'
}

# Read `[workspace.package] version` from Cargo.toml text.
export def read-version [cargo: string]: nothing -> string {
    $cargo | from toml | get workspace.package.version
}

# Rewrite the workspace version and every internal `dodai-*` dependency
# version in a root Cargo.toml text. Other lines are untouched.
export def bump-workspace-text [cargo: string, version: string]: nothing -> string {
    mut in_pkg = false
    mut out = []
    for line in ($cargo | lines) {
        let t = ($line | str trim)
        if ($t | str starts-with '[') { $in_pkg = ($t == '[workspace.package]') }
        let new = if $in_pkg and ($line =~ '^version\s*=') {
            $line | str replace --regex '"[^"]+"' $'"($version)"'
        } else if ($line =~ '^dodai-[a-z-]+\s*=\s*\{') {
            $line | str replace --regex 'version\s*=\s*"[^"]+"' $'version = "($version)"'
        } else { $line }
        $out = ($out | append $new)
    }
    $out | str join "\n"
}

# The `## [version]` section of a changelog (without its heading), or "" when there is none.
# A hand-written section wins over one generated from commits.
export def changelog-section [text: string, version: string]: nothing -> string {
    let lines = ($text | lines)
    let head = $"## [($version)]"
    let starts = ($lines | enumerate | where {|r| $r.item | str starts-with $head } | get index)
    if ($starts | is-empty) { return "" }
    let rest = ($lines | skip (($starts | first) + 1))
    let stops = ($rest | enumerate | where {|r| $r.item | str starts-with "## [" } | get index)
    let body = if ($stops | is-empty) { $rest } else { $rest | first ($stops | first) }
    $body | str join "\n" | str trim
}

# Crates CI publishes, in dependency order (core before adapters). Dash, iced, dioxus, leptos, yew,
# egui, slint, tui and the facade are in development and not released yet. `dodai-charts` is listed
# because topcoat and bevy depend on it: it must be published before them, so the owner's go-ahead
# is needed before the next `v*` tag.
export def publish-order []: nothing -> list<string> {
    ["dodai-frost" "dodai-fx" "dodai-spec" "dodai-core" "dodai-icons" "dodai-gpui" "dodai-shaders" "dodai-charts" "dodai-topcoat" "dodai-bevy"]
}
