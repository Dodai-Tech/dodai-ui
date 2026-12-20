#!/usr/bin/env nu
use std/assert
use runner.nu *
use ../design/material-font-preflight.nu [check-material-font-inventory]

def inventory [faces: list<record>]: nothing -> string {
    {SPFontsDataType: ($faces | each {|face| {
        path: $face.path, enabled: ($face | get -o file_enabled | default 'yes'), valid: 'yes',
        typefaces: [{family: $face.family, style: $face.style, enabled: ($face | get -o enabled | default 'yes'), valid: ($face | get -o valid | default 'yes')}]
    }})} | to json --raw
}

def good []: nothing -> list<record> {
    [{family: 'Roboto', style: 'Regular', path: '/fonts/Roboto.ttf'}, {family: 'Roboto Mono', style: 'Regular', path: '/fonts/RobotoMono.ttf'}]
}

def run-inventory [faces: list<record>]: nothing -> list<record> {
    let json = (inventory $faces)
    check-material-font-inventory { {exit_code: 0, stdout: $json, stderr: ''} }
}

def failure [cmd: closure]: nothing -> string {
    try { do $cmd; 'unexpected success' } catch {|err| $err.msg}
}

def "test exact Material faces pass and keep paths" [] {
    assert equal (run-inventory (good)) (good)
}

def "test similar names and wrong style do not satisfy exact faces" [] {
    let cases = [
        [{family: 'Roboto Condensed', style: 'Regular', path: '/a'}, {family: 'Roboto Mono', style: 'Regular', path: '/b'}]
        [{family: 'Roboto', style: 'Bold', path: '/a'}, {family: 'Roboto Mono', style: 'Regular', path: '/b'}]
        [{family: 'Roboto', style: 'Regular', path: '/a'}, {family: 'Roboto Mono', style: 'Regular Italic', path: '/b'}]
    ]
    for faces in $cases {
        assert ((failure { run-inventory $faces }) | str contains 'expected one')
    }
}

def "test disabled invalid and duplicate faces fail closed" [] {
    for replacement in [
        {family: 'Roboto', style: 'Regular', path: '/a', enabled: 'no'}
        {family: 'Roboto', style: 'Regular', path: '/a', valid: 'no'}
        {family: 'Roboto', style: 'Regular', path: '/a', file_enabled: 'no'}
    ] {
        let faces = [$replacement (good | get 1)]
        assert ((failure { run-inventory $faces }) | str contains 'Roboto Regular has 0')
    }
    let duplicate = ((good) | append {family: 'Roboto', style: 'Regular', path: '/other'})
    assert ((failure { run-inventory $duplicate }) | str contains 'Roboto Regular has 2')
}

def "test missing tool process failures and malformed output fail clearly" [] {
    assert ((failure { check-material-font-inventory { error make {msg: 'not found'} } }) | str contains 'cannot run macOS system_profiler')
    assert ((failure { check-material-font-inventory { {exit_code: 2, stdout: '', stderr: 'not supported'} } }) | str contains 'system_profiler failed (exit 2): not supported')
    assert ((failure { check-material-font-inventory { {exit_code: 0, stdout: '{', stderr: ''} } }) | str contains 'invalid JSON')
    assert ((failure { check-material-font-inventory { {exit_code: 0, stdout: '{}', stderr: ''} } }) | str contains 'no SPFontsDataType')
    assert ((failure { check-material-font-inventory { {exit_code: 0, stdout: '{"SPFontsDataType":[{}]}', stderr: ''} } }) | str contains 'malformed font inventory file')
    assert ((failure { check-material-font-inventory { {exit_code: 0, stdout: '{"SPFontsDataType":[{"path":"/a","enabled":"yes","valid":"yes","typefaces":[{}]}]}', stderr: ''} } }) | str contains 'malformed font inventory face')
}

def main [] { run-tests }
