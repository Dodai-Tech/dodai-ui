#!/usr/bin/env nu
# Keep the Material design tied to the Material 3 spec (m3.material.io).
#
#   nu scripts/m3.nu sync    fetch every page in docs/m3/refs.toml into docs/m3/snapshots/
#   nu scripts/m3.nu check   fetch again and list the pages whose text changed (exit 1 if any)
#   nu scripts/m3.nu spec    print the Markdown table of references (used by design.nu spec)
#
# The spec pages are rendered by script, so a headless browser loads them; it needs Brave or Chrome.

const BROWSERS = [
    "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser"
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
    "/usr/bin/google-chrome"
    "/usr/bin/chromium"
]

def refs []: nothing -> record {
    open docs/m3/refs.toml
}

def browser []: nothing -> string {
    let found = ($BROWSERS | where { $in | path exists })
    if ($found | is-empty) { error make { msg: "no headless browser found (Brave or Chrome)" } }
    $found | first
}

# The visible text of one spec page.
def page-text [url: string]: nothing -> string {
    let html = (^(browser) --headless=new --disable-gpu --virtual-time-budget=20000 --dump-dom $url e> /dev/null)
    $html
    | ^perl -0pe 's/<(script|style|noscript)[^>]*>.*?<\/\1>//gs; s/<[^>]+>/\n/g'
    | str replace --all '&amp;' '&' | str replace --all '&nbsp;' ' ' | str replace --all '&#39;' "'"
    | lines | each { str trim } | where { $in != "" } | str join "\n"
}

# Page text between the page header and the footer, so menus and footers do not cause noise.
def spec-body [text: string]: nothing -> string {
    let lines = ($text | lines)
    let from = ($lines | enumerate | where item =~ '^Variants$|^Overview$|^Specs$' | get -o 0.index | default 0)
    let to = ($lines | enumerate | where item =~ '^Up next$' | get -o 0.index | default ($lines | length))
    $lines | skip $from | first ($to - $from) | str join "\n"
}

def pages []: nothing -> list<record> {
    let r = (refs)
    $r.component | each { |c|
        { slug: $c.slug, url: $"($r.base)/($c.slug)/specs", file: $"docs/m3/snapshots/($c.slug).txt" }
    }
}

def "main sync" [--only: string = ""] {
    mkdir docs/m3/snapshots
    for p in (pages | where { $only == "" or $in.slug == $only }) {
        let body = (spec-body (page-text $p.url))
        if ($body | str length) < 200 {
            print $"(ansi red)($p.slug): page came back empty, not saved(ansi reset)"
        } else {
            $body | save --force $p.file
            print $"($p.slug): ($body | lines | length) lines"
        }
    }
}

def "main check" [--only: string = ""] {
    mut changed = []
    for p in (pages | where { $only == "" or $in.slug == $only }) {
        if not ($p.file | path exists) { $changed = ($changed | append $"($p.slug) \(no snapshot\)"); continue }
        let now = (spec-body (page-text $p.url))
        if ($now | str length) < 200 { print $"($p.slug): fetch failed, skipped"; continue }
        if $now != (open --raw $p.file) { $changed = ($changed | append $p.slug) }
    }
    if ($changed | is-empty) { print "Material 3 spec pages: unchanged" } else {
        print $"Changed on m3.material.io: ($changed | str join ', ')"
        print "Read the page, update the code and docs/m3/refs.toml, then `nu scripts/m3.nu sync --only <slug>`."
        exit 1
    }
}

def "main spec" []: nothing -> string {
    let r = (refs)
    let rows = ($r.component | each { |c|
        $"| [($c.name)]\(($r.base)/($c.slug)/specs\) | ($c.types | each { $'`($in)`' } | str join ', ') | ($c.status) | ($c.notes? | default '')(if ($c.extras? | is-empty) { '' } else { $' Own extras, deliberate: ($c.extras | each { $"`($in)`" } | str join ", ").' }) |"
    })
    [
        "| Material 3 page | Types | Status | Notes |"
        "|---|---|---|---|"
        ...$rows
    ] | str join "\n"
}

def main [] {
    print "usage: nu scripts/m3.nu <sync|check|spec> [--only <slug>]"
}
