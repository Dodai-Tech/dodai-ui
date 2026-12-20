#!/usr/bin/env nu
use std/assert
use runner.nu *
use ../design.nu [run-fixture-checks]

def "test fixture scheduler: four jobs run concurrently and finish before returning" [] {
    let tmp = (mktemp --directory)
    let jobs = ([a b c d] | each { |name| {name: $name} })
    let outcome = (try {
        run-fixture-checks $jobs { |job|
            "started" | save $"($tmp)/($job.name)"
            mut count = 0
            while ((glob $"($tmp)/*" | length) < 4) and $count < 100 {
                sleep 20ms
                $count = $count + 1
            }
            if ((glob $"($tmp)/*" | length) < 4) {
                {exit_code: 1, stderr: "four-way rendezvous timed out", stdout: ""}
            } else {
                sleep 20ms
                "done" | save --force $"($tmp)/($job.name)"
                {exit_code: 0, stdout: "[]", stderr: ""}
            }
        }
        {ok: true}
    } catch { |err| {ok: false, msg: $err.msg} })
    let completed = (glob $"($tmp)/*" | each { |f| open --raw $f } | all { |s| $s == "done" })
    rm -rf $tmp
    assert $outcome.ok
    assert $completed
}

def "test fixture scheduler: concurrency is bounded and failure waits for all jobs" [] {
    let tmp = (mktemp --directory)
    mkdir $"($tmp)/active" $"($tmp)/done" $"($tmp)/over"
    let jobs = (1..12 | each { |i| {name: ($i | into string)} })
    let result = (try {
        run-fixture-checks $jobs { |job|
            "active" | save $"($tmp)/active/($job.name)"
            if ((glob $"($tmp)/active/*" | length) > 4) {
                "over" | save $"($tmp)/over/($job.name)"
            }
            sleep 80ms
            rm $"($tmp)/active/($job.name)"
            "done" | save $"($tmp)/done/($job.name)"
            if $job.name == '1' { {exit_code: 3, stdout: "", stderr: "failed"} } else { {exit_code: 0, stdout: "[]", stderr: ""} }
        }
        "unexpected success"
    } catch { |err| $err.msg })
    let done = (glob $"($tmp)/done/*" | length)
    let over = (glob $"($tmp)/over/*" | length)
    rm -rf $tmp
    assert ($result | str contains '1 fixture mismatch: process exited 3')
    assert equal $done 12
    assert equal $over 0
}

def "test fixture scheduler: failures are ordered and fail closed" [] {
    let jobs = ([bad-json exit mismatch throws non-array] | each { |name| {name: $name} })
    let result = (try {
        run-fixture-checks $jobs { |job|
            match $job.name {
                bad-json => {exit_code: 0, stdout: "invalid", stderr: ""}
                exit => {exit_code: 8, stdout: "[]", stderr: "missing executable"}
                mismatch => {exit_code: 0, stdout: '["wrong geometry", "wrong fill"]', stderr: ""}
                throws => { error make {msg: "script missing"} }
                non-array => {exit_code: 0, stdout: '{}', stderr: ""}
            }
        }
        "unexpected success"
    } catch { |err| $err.msg })
    let names = ($result | lines | each { split row ' fixture mismatch:' | first })
    assert equal $names [bad-json exit mismatch throws non-array]
    assert ($result | str contains 'process exited 8: missing executable')
    assert ($result | str contains 'wrong geometry; wrong fill')
    assert ($result | str contains 'checker failed: script missing')
    assert equal ($result | parse --regex 'JSON array of strings' | length) 2
}

def "test fixture scheduler: empty batch and array types" [] {
    run-fixture-checks [] { |job| error make {msg: "unexpected job"} }
    assert error { run-fixture-checks [{name: bad}] { |job| {exit_code: 0, stdout: '[1]', stderr: ""} } }
    assert error { run-fixture-checks [{name: blank}] { |job| {exit_code: 0, stdout: '[""]', stderr: ""} } }
    run-fixture-checks [{name: font}] { |job| {exit_code: 0, stdout: '[]', stderr: ""} }
}

def main [] { run-tests }
