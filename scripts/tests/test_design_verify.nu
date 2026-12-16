#!/usr/bin/env nu
# Regression tests for design-file variable identity verification.
use std/assert
use runner.nu *
use ../lib/design_verify.nu [token-paths variable-differences capture-scale]

def "test design verify: nested token paths" [] {
    let tokens = {color: {primary: {'$value': '#fff'}, nested: {accent: {'$value': '#000'}}}, size: {control: {'$value': 40}}}
    assert equal (token-paths $tokens | sort) [color/nested/accent color/primary size/control]
}

def "test design verify: matching identities" [] {
    assert equal (variable-differences ["a/color/x" "b/color/x"] ["b/color/x" "a/color/x"]) {missing: [], extra: [], duplicates: []}
    assert equal (variable-differences [] []) {missing: [], extra: [], duplicates: []}
    assert equal (variable-differences ["a/x"] [] | get missing) ["a/x"]
}

def "test design verify: same count does not hide a renamed variable" [] {
    let diff = (variable-differences ["a/x" "b/x"] ["a/x" "b/y"])
    assert equal $diff.missing ["b/x"]
    assert equal $diff.extra ["b/y"]
}

def "test design verify: duplicate variable fails even when sets match" [] {
    assert equal (variable-differences ["a/x"] ["a/x" "a/x"] | get duplicates) ["a/x"]
}

def "test design compare: retina scale ignores window rounding" [] {
    assert equal (capture-scale 3232 1615) 2
    assert equal (capture-scale 1600 1600) 1
    assert error { capture-scale 800 0 }
    assert error { capture-scale 2500 1600 }
}

def "test design compare: rectangle components are exported not captions" [] {
    let js = 'const fs = require("fs"); const src = fs.readFileSync("scripts/design/frame-ids.js", "utf8").replace("PAGE", "Components"); const node = (type,id) => ({name:"Divider",type,id,width:200,height:1}); const figma = {root:{children:[{name:"Components",children:[node("RECTANGLE","shape"),node("TEXT","caption")]}]}}; const result = new Function("figma",src)(figma); if (result.Divider?.id !== "shape") process.exit(1);'
    let result = (do { ^bun -e $js } | complete)
    assert equal $result.exit_code 0
}

def main [] { run-tests }
