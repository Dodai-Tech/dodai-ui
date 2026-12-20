#!/usr/bin/env nu
# Non-GUI prerequisite for the Material Button/TextInput comparison pilot.
# Usage: nu scripts/design/material-font-preflight.nu
# System Profiler reports installed/enabled/valid faces; it cannot prove that
# gpui or OpenPencil will select the same face, or rule out runtime fallback.

# Validate inventory and require one unambiguous exact Regular face per family.
export def material-fonts-from-inventory [inventory: any]: nothing -> list<record> {
    if (($inventory | describe | str starts-with 'record') == false) {
        error make {msg: 'font inventory is not a JSON object'}
    }
    let files = ($inventory | get -o SPFontsDataType)
    if not ((($files | describe | str starts-with 'list') or ($files | describe | str starts-with 'table')) and not ($files | is-empty)) {
        error make {msg: 'font inventory has no SPFontsDataType list'}
    }
    mut faces = []
    for file in $files {
        if not (($file | describe | str starts-with 'record') and (($file | get -o path | describe) == 'string') and (($file | get -o enabled | describe) == 'string') and (($file | get -o valid | describe) == 'string') and ((($file | get -o typefaces | describe | str starts-with 'list') or ($file | get -o typefaces | describe | str starts-with 'table')))) {
            error make {msg: 'malformed font inventory file record'}
        }
        for face in $file.typefaces {
            if not (($face | describe | str starts-with 'record') and (($face | get -o family | describe) == 'string') and (($face | get -o style | describe) == 'string') and (($face | get -o enabled | describe) == 'string') and (($face | get -o valid | describe) == 'string')) {
                error make {msg: 'malformed font inventory face record'}
            }
            if $file.enabled == 'yes' and $file.valid == 'yes' and $face.enabled == 'yes' and $face.valid == 'yes' {
                $faces = ($faces | append {family: $face.family, style: $face.style, path: $file.path})
            }
        }
    }
    let available = $faces
    mut chosen = []
    mut problems = []
    for family in [Roboto 'Roboto Mono'] {
        let matches = ($available | where {|face| $face.family == $family and $face.style == 'Regular' })
        if ($matches | length) != 1 {
            $problems = ($problems | append $"($family) Regular has ($matches | length) enabled, valid exact matches \(expected one)")
        } else {
            $chosen = ($chosen | append $matches.0)
        }
    }
    if not ($problems | is-empty) {
        error make {msg: $"font prerequisite: ($problems | str join '; '); inspect macOS font inventory for missing or duplicate faces"}
    }
    $chosen
}

# Injectable process result keeps missing-tool, failure and malformed-output paths testable.
export def check-material-font-inventory [inventory_command: closure]: nothing -> list<record> {
    let result = (try { do $inventory_command } catch { |err|
        error make {msg: $"cannot run macOS system_profiler: ($err.msg)"}
    })
    if not (($result | describe | str starts-with 'record') and (($result | get -o exit_code | describe) == 'int') and (($result | get -o stdout | describe) == 'string') and (($result | get -o stderr | describe) == 'string')) {
        error make {msg: 'invalid system_profiler process result'}
    }
    if $result.exit_code != 0 {
        error make {msg: $"system_profiler failed \(exit ($result.exit_code)): ($result.stderr | str trim)"}
    }
    let inventory = (try { $result.stdout | from json } catch {
        error make {msg: 'system_profiler returned invalid JSON'}
    })
    material-fonts-from-inventory $inventory
}

def main [] {
    let faces = (check-material-font-inventory { ^/usr/sbin/system_profiler SPFontsDataType -detailLevel full -json | complete })
    for face in $faces { print $"found ($face.family) ($face.style): ($face.path)" }
    print 'Inventory only: gpui and OpenPencil selection and fallback are not verified; confirm the actual rendered face before comparing.'
}
