#!/usr/bin/env nu
# Publish one crate to crates.io, skipping if that exact version already exists.
# Usage: nu scripts/ci/publish_crate.nu <crate>      (needs CARGO_REGISTRY_TOKEN; the workflows set it from the CRATES_IO_TOKEN secret)

def main [crate: string] {
    let version = (open Cargo.toml | get workspace.package.version)
    let url = $"https://crates.io/api/v1/crates/($crate)/($version)"
    let exists = (try { http get --full --allow-errors $url | get status } catch { 0 }) == 200
    if $exists {
        print $"($crate) ($version) already published — skipping."
        return
    }
    # The index can lag behind an upload, so the check above misses it; crates.io then answers
    # "already uploaded". That is a skip, not a failure: the next crate must still go out.
    let out = (do { ^cargo publish -p $crate --locked } | complete)
    print $out.stdout
    print -e $out.stderr
    if $out.exit_code != 0 {
        if ($out.stderr | str contains "already uploaded") {
            print $"($crate) ($version) was already uploaded — skipping."
            return
        }
        error make { msg: $"cargo publish -p ($crate) failed" }
    }
}
