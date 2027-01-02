#!/usr/bin/env nu
use std/assert
use runner.nu *
use ../lib/design_verify.nu [selected-frame-ids selected-frame-manifest]

def "test design frame paths: exact nested targets reject missing and ambiguity" [] {
    let js = '
const fs = require("fs"), assert = require("assert");
const src = fs.readFileSync("scripts/design/frame-ids.js", "utf8");
const node = (name, type, id, children) => ({name,type,id,width:200,height:40,...(children ? {children} : {})});
const button = node("Variant=primary, State=idle", "COMPONENT", "button");
const set = node("Button", "COMPONENT_SET", "set", [button]);
const textInput = node("TextInput", "FRAME", "input");
const caption = node("TextInput", "TEXT", "caption");
const page = node("Material / Components", "PAGE", "components", [textInput, caption]);
const buttonPage = node("Material / Button", "PAGE", "buttons", [set]);
const figma = {root:{children:[page,buttonPage]}};
const paths = {Button:["Material / Button","Button","Variant=primary, State=idle"], TextInput:["Material / Components","TextInput"]};
const run = targets => new Function("figma",src.replaceAll("PAGE","Material / Components").replace("/*TARGETS*/null", targets === null ? "null" : JSON.stringify(JSON.stringify(targets))))(figma);
const ok = () => { const r=run(paths); assert.deepStrictEqual(r.errors,[]); assert.strictEqual(r.targets.Button.id,"button"); assert.strictEqual(r.targets.TextInput.id,"input"); assert.deepStrictEqual({w:r.targets.TextInput.w,h:r.targets.TextInput.h},{w:200,h:40}); };
const bad = fragment => assert(run(paths).errors.some(e => e.includes(fragment)));
ok(); button.name="wrong"; bad("matched 0"); button.name="Variant=primary, State=idle"; ok();
set.children.push({...button,id:"dupe"}); bad("matched 2"); set.children.pop(); ok();
figma.root.children.push({...buttonPage,id:"duplicate page"}); bad("matched 2"); figma.root.children.pop(); ok();
page.children.push({...textInput,id:"duplicate input"}); bad("matched 2"); page.children.pop(); ok();
textInput.width=0; bad("invalid id or dimensions"); textInput.width=200; ok();
assert(run({}).errors.length); assert(run({Button:["Material / Button"]}).errors.length);
assert(run({"../evil":["Material / Components","TextInput"]}).errors.length);
assert(run({Button:["Swiss / Button","Button"]}).errors.length);
assert(run({A:["Material / Components","TextInput"], B:["Material / Components","TextInput"]}).errors.some(e=>e.includes("duplicates another resolved node")));
assert(run({"A B":["Material / Components","TextInput"],"A/B":["Material / Components","TextInput"]}).errors.some(e=>e.includes("collides")));
const raw = text => new Function("figma",src.replaceAll("PAGE","Material / Components").replace("/*TARGETS*/null",JSON.stringify(text)))(figma);
assert(raw("null").errors.length); assert(raw("{").errors.length);
const inputPath=JSON.stringify(paths.TextInput);
assert(raw(`{"TextInput":${inputPath},"Text\\u0049nput":${inputPath}}`).errors.some(e=>e.includes("duplicate target alias")));
const legacy=run(null); assert.strictEqual(legacy.TextInput.id,"input");
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0 $result.stderr
}

def "test design frame paths: failures and missing manifest names fail closed" [] {
    let ids = (selected-frame-ids {targets: {Button: {id: "b", w: 80, h: 40}, TextInput: {id: "i", w: 200, h: 40}}, errors: []})
    let selected = (selected-frame-manifest $ids "window\t1000\t500\nOther\t0\t0\t100\t100\nButton\t0\t0\t80\t40\nTextInput\t0\t50\t200\t40")
    assert equal $selected "window\t1000\t500\nButton\t0\t0\t80\t40\nTextInput\t0\t50\t200\t40"
    for invalid in [
        "not-a-window\nButton\t0\t0\t80\t40\nTextInput\t0\t50\t200\t40"
        "window\t1000\t0\nButton\t0\t0\t80\t40\nTextInput\t0\t50\t200\t40"
        "window\t1000\t500\nButton\tbad\nTextInput\tbad"
        "window\t1000\t500\nButton\tNaN\t0\t80\t40\nTextInput\t0\t50\t200\t40"
        "window\t1000\t500\nButton\t0\t0\t1e9999\t40\nTextInput\t0\t50\t200\t40"
        "window\t1000\t500\nButton\t-1\t0\t80\t40\nTextInput\t0\t50\t200\t40"
        "window\t1000\t500\nButton\t0\t0\t0\t40\nTextInput\t0\t50\t200\t40"
    ] {
        assert error { selected-frame-manifest $ids $invalid }
    }
    assert error { selected-frame-manifest $ids "window\t1000\t500\nButton\t0\t0\t80\t40" }
    assert error { selected-frame-manifest $ids "window\t1000\t500\nButton\t0\t0\t80\t40\nButton\t0\t0\t80\t40\nTextInput\t0\t50\t200\t40" }
    assert error { selected-frame-ids {targets: {}, errors: ["missing Button"]} }
    assert error { selected-frame-ids {targets: {}, errors: []} }
    assert error { selected-frame-ids {targets: {Button: {}}, errors: "bad"} }
    assert error { selected-frame-ids {targets: {Button: {}}, errors: []} }
    assert error { selected-frame-ids {targets: {Button: {id: "b", w: 0, h: 40}}, errors: []} }
}

def "test design frame paths: target file is not deleted with comparison output" [] {
    let root = (mktemp --directory)
    let script = ("scripts/compare-frames.nu" | path expand)
    let out = $"($root)/dist/compare/material"
    mkdir $out
    let fig = $"($root)/input.fig"
    let targets = $"($out)/targets.json"
    "keep fig" | save $fig
    "keep targets" | save $targets
    let result = (do { cd $root; ^nu $script --fig $fig --targets-json $targets } | complete)
    assert ($result.exit_code != 0)
    assert ($result.stderr | str contains 'target file must not be inside')
    assert equal (open --raw $targets) "keep targets"
    rm -rf $root
}

# The external commands below are stand-ins, not Cargo, the gpui GUI, or screenshot tools.
def "test design frame paths: progressbar pilot selects dedicated grid" [] {
    let root = (mktemp --directory)
    let script = ("scripts/compare-frames.nu" | path expand)
    let scripts = ("scripts" | path expand)
    mkdir $"($root)/bin" $"($root)/target/debug/examples"
    ^ln -s $scripts $"($root)/scripts"
    "fig" | save $"($root)/input.fig"
    # The checked-in map and equivalent JSON must select the same grid.
    '{ "ProgressBar" : [ "Material / Components" , "ProgressBar" ] }' | save $"($root)/targets.json"
    '#!/bin/sh
if [ "$6" = size ]; then echo "2000 1000"; elif [ "$6" = probe ]; then cat "$8" > probe-manifest; fi
' | save $"($root)/bin/cargo"
    '#!/bin/sh
echo '{"targets":{"ProgressBar":{"id":"p","w":220,"h":4}},"errors":[]}'
' | save $"($root)/bin/bunx"
    '#!/bin/sh
printf "[{\"id\":123,\"pid\":%s}]\n" "$(cat frame.pid)"
' | save $"($root)/bin/osascript"
    '#!/bin/sh
exit 0
' | save $"($root)/bin/screencapture"
    '#!/bin/sh
exit 0
' | save $"($root)/bin/magick"
    '#!/bin/sh
echo $$ > frame.pid
printf "%s" "$DODAI_FRAME_PILOT" > frame-pilot
printf "window\t1000\t500\nOther\t0\t0\t100\t40\nProgressBar\t0\t50\t260\t44\n"
exec sleep 30
' | save $"($root)/target/debug/examples/frames"
    ^chmod +x $"($root)/bin/cargo" $"($root)/bin/bunx" $"($root)/bin/osascript" $"($root)/bin/screencapture" $"($root)/bin/magick" $"($root)/target/debug/examples/frames"
    for target in ['targets.json' 'scripts/design/material-progressbar-targets.json'] {
        let result = (do { cd $root; with-env { PATH: ($env.PATH | prepend $"($root)/bin") } { ^nu $script --design material --fig input.fig --targets-json $target --wait 2sec --probe } } | complete)
        assert equal $result.exit_code 0 $result.stderr
        assert equal (open --raw $"($root)/frame-pilot") 'material-progressbar'
        let selected = (open --raw $"($root)/probe-manifest")
        assert ($selected | str contains 'ProgressBar')
        assert (not ($selected | str contains 'Other'))
    }
    rm -rf $root
}

def "test design frame paths: iconbutton pilot selects dedicated grid" [] {
    let root = (mktemp --directory)
    let script = ("scripts/compare-frames.nu" | path expand)
    let scripts = ("scripts" | path expand)
    mkdir $"($root)/bin" $"($root)/target/debug/examples"
    ^ln -s $scripts $"($root)/scripts"
    "fig" | save $"($root)/input.fig"
    # The checked-in map and an equivalently formatted JSON must select the same grid.
    '{ "IconButton" : [ "Material / Components" , "IconButton" ] }' | save $"($root)/targets.json"
    '#!/bin/sh
if [ "$6" = size ]; then echo "2000 1000"; elif [ "$6" = probe ]; then cat "$8" > probe-manifest; fi
' | save $"($root)/bin/cargo"
    '#!/bin/sh
echo '{"targets":{"IconButton":{"id":"i","w":40,"h":40}},"errors":[]}'
' | save $"($root)/bin/bunx"
    '#!/bin/sh
printf "[{\"id\":123,\"pid\":%s}]\n" "$(cat frame.pid)"
' | save $"($root)/bin/osascript"
    '#!/bin/sh
exit 0
' | save $"($root)/bin/screencapture"
    '#!/bin/sh
exit 0
' | save $"($root)/bin/magick"
    '#!/bin/sh
echo $$ > frame.pid
printf "%s" "$DODAI_FRAME_PILOT" > frame-pilot
printf "window\t1000\t500\nOther\t0\t0\t100\t40\nIconButton\t0\t50\t80\t80\n"
exec sleep 30
' | save $"($root)/target/debug/examples/frames"
    ^chmod +x $"($root)/bin/cargo" $"($root)/bin/bunx" $"($root)/bin/osascript" $"($root)/bin/screencapture" $"($root)/bin/magick" $"($root)/target/debug/examples/frames"
    for target in ['targets.json' 'scripts/design/material-iconbutton-targets.json'] {
        let result = (do { cd $root; with-env { PATH: ($env.PATH | prepend $"($root)/bin") } { ^nu $script --design material --fig input.fig --targets-json $target --wait 2sec --probe } } | complete)
        assert equal $result.exit_code 0 $result.stderr
        assert equal (open --raw $"($root)/frame-pilot") 'material-iconbutton'
        let selected = (open --raw $"($root)/probe-manifest")
        assert ($selected | str contains 'IconButton')
        assert (not ($selected | str contains 'Other'))
    }
    rm -rf $root
}

def "test design frame paths: divider pilot selects dedicated grid" [] {
    let root = (mktemp --directory)
    let script = ("scripts/compare-frames.nu" | path expand)
    let scripts = ("scripts" | path expand)
    mkdir $"($root)/bin" $"($root)/target/debug/examples"
    ^ln -s $scripts $"($root)/scripts"
    "fig" | save $"($root)/input.fig"
    # The checked-in map and an equivalently formatted JSON must select the same grid.
    '{ "Divider" : [ "Material / Components" , "Divider" ] }' | save $"($root)/targets.json"
    '#!/bin/sh
if [ "$6" = size ]; then echo "2000 1000"; elif [ "$6" = probe ]; then cat "$8" > probe-manifest; fi
' | save $"($root)/bin/cargo"
    '#!/bin/sh
echo '{"targets":{"Divider":{"id":"d","w":200,"h":1}},"errors":[]}'
' | save $"($root)/bin/bunx"
    '#!/bin/sh
printf "[{\"id\":123,\"pid\":%s}]\n" "$(cat frame.pid)"
' | save $"($root)/bin/osascript"
    '#!/bin/sh
exit 0
' | save $"($root)/bin/screencapture"
    '#!/bin/sh
exit 0
' | save $"($root)/bin/magick"
    '#!/bin/sh
echo $$ > frame.pid
printf "%s" "$DODAI_FRAME_PILOT" > frame-pilot
printf "window\t1000\t500\nOther\t0\t0\t100\t40\nDivider\t0\t50\t240\t41\n"
exec sleep 30
' | save $"($root)/target/debug/examples/frames"
    ^chmod +x $"($root)/bin/cargo" $"($root)/bin/bunx" $"($root)/bin/osascript" $"($root)/bin/screencapture" $"($root)/bin/magick" $"($root)/target/debug/examples/frames"
    for target in ['targets.json' 'scripts/design/material-divider-targets.json'] {
        let result = (do { cd $root; with-env { PATH: ($env.PATH | prepend $"($root)/bin") } { ^nu $script --design material --fig input.fig --targets-json $target --wait 2sec --probe } } | complete)
        assert equal $result.exit_code 0 $result.stderr
        assert equal (open --raw $"($root)/frame-pilot") 'material-divider'
        let selected = (open --raw $"($root)/probe-manifest")
        assert ($selected | str contains 'Divider')
        assert (not ($selected | str contains 'Other'))
    }
    rm -rf $root
}

def "test design frame paths: missing gpui entry fails before capture and kills job" [] {
    let root = (mktemp --directory)
    let script = ("scripts/compare-frames.nu" | path expand)
    let scripts = ("scripts" | path expand)
    mkdir $"($root)/bin" $"($root)/target/debug/examples" $"($root)/dist/compare/material"
    ^ln -s $scripts $"($root)/scripts"
    "fig" | save $"($root)/input.fig"
    '{"Button":["Material / Button","Button","Variant=primary, State=idle"],"TextInput":["Material / Components","TextInput"]}' | save $"($root)/targets.json"
    '#!/bin/sh
exit 0
' | save $"($root)/bin/cargo"
    '#!/bin/sh
echo '{"targets":{"Button":{"id":"b","w":100,"h":40},"TextInput":{"id":"i","w":200,"h":40}},"errors":[]}'
' | save $"($root)/bin/bunx"
    '#!/bin/sh
printf "[{\"id\":123,\"pid\":%s}]\n" "$(cat frame.pid)"
' | save $"($root)/bin/osascript"
    '#!/bin/sh
touch captured
' | save $"($root)/bin/screencapture"
    '#!/bin/sh
echo $$ > frame.pid
printf "window\t1000\t500\nButton\t0\t0\t100\t40\n"
exec sleep 30
' | save $"($root)/target/debug/examples/frames"
    ^chmod +x $"($root)/bin/cargo" $"($root)/bin/bunx" $"($root)/bin/osascript" $"($root)/bin/screencapture" $"($root)/target/debug/examples/frames"
    let result = (do { cd $root; with-env { PATH: ($env.PATH | prepend $"($root)/bin") } { ^nu $script --fig input.fig --targets-json targets.json --wait 2sec } } | complete)
    assert ($result.exit_code != 0)
    assert ($result.stderr | str contains 'TextInput matched 0 entries') $result.stderr
    assert (not ($"($root)/captured" | path exists))
    let alive = (do { ^sh -c 'kill -0 "$(cat "$1")" 2>/dev/null' -- $"($root)/frame.pid" } | complete)
    assert ($alive.exit_code != 0) 'frame subprocess leaked after manifest validation failed'
    rm -rf $root
}

def "test design frame paths: ambiguous windows fail before capture and clean job" [] {
    let root = (mktemp --directory)
    let script = ("scripts/compare-frames.nu" | path expand)
    let scripts = ("scripts" | path expand)
    mkdir $"($root)/bin" $"($root)/target/debug/examples"
    ^ln -s $scripts $"($root)/scripts"
    "fig" | save $"($root)/input.fig"
    '#!/bin/sh
exit 0
' | save $"($root)/bin/cargo"
    '#!/bin/sh
echo '{"Button":{"id":"b","w":100,"h":40}}'
' | save $"($root)/bin/bunx"
    '#!/bin/sh
pid=$(cat frame.pid)
if [ "$MOCK_LATE" = 1 ] && [ ! -f window-seen ]; then
  touch window-seen; printf "[{\"id\":123,\"pid\":%s}]\n" "$pid"
elif [ "$MOCK_LATE" = foreign ]; then
  printf "[{\"id\":123,\"pid\":%s}]\n" "$((pid + 1))"
else
  printf "[{\"id\":123,\"pid\":%s},{\"id\":456,\"pid\":%s}]\n" "$pid" "$pid"
fi
' | save $"($root)/bin/osascript"
    '#!/bin/sh
touch captured
' | save $"($root)/bin/screencapture"
    '#!/bin/sh
echo $$ > frame.pid
printf "window\t1000\t500\nButton\t0\t0\t100\t40\n"
exec sleep 30
' | save $"($root)/target/debug/examples/frames"
    ^chmod +x $"($root)/bin/cargo" $"($root)/bin/bunx" $"($root)/bin/osascript" $"($root)/bin/screencapture" $"($root)/target/debug/examples/frames"
    for late in ['0' '1' 'foreign'] {
        let result = (do { cd $root; with-env { PATH: ($env.PATH | prepend $"($root)/bin"), MOCK_LATE: $late } { ^nu $script --fig input.fig --wait 2sec } } | complete)
        assert ($result.exit_code != 0)
        let expected = if $late == 'foreign' { 'does not belong to the launched process' } else { 'multiple frames windows' }
        assert ($result.stderr | str contains $expected) $result.stderr
        assert (not ($"($root)/captured" | path exists))
        let alive = (do { ^sh -c 'kill -0 "$(cat "$1")" 2>/dev/null' -- $"($root)/frame.pid" } | complete)
        assert ($alive.exit_code != 0) 'frame subprocess leaked after ambiguous window lookup'
    }
    rm -rf $root
}

# A matching ID is insufficient if its process changes between lookup and capture.
def "test design frame paths: changed or invalid owner pid fails closed" [] {
    for mode in ['changed' 'zero' 'negative' 'string' 'missing' 'null'] {
        let root = (mktemp --directory)
        let script = ("scripts/compare-frames.nu" | path expand)
        let scripts = ("scripts" | path expand)
        mkdir $"($root)/bin" $"($root)/target/debug/examples"
        ^ln -s $scripts $"($root)/scripts"
        "fig" | save $"($root)/input.fig"
        '#!/bin/sh
exit 0
' | save $"($root)/bin/cargo"
        '#!/bin/sh
echo '{"Button":{"id":"b","w":100,"h":40}}'
' | save $"($root)/bin/bunx"
        '#!/bin/sh
pid=$(cat frame.pid)
echo lookup >> lookup-count
case "$MOCK_OWNER" in
  changed)
    if [ "$(wc -l < lookup-count)" -eq 1 ]; then
      printf "[{\"id\":123,\"pid\":%s}]\n" "$pid"
    else
      printf "[{\"id\":123,\"pid\":%s}]\n" "$((pid + 1))"
    fi ;;
  zero) echo "[{\"id\":123,\"pid\":0}]" ;;
  negative) echo "[{\"id\":123,\"pid\":-1}]" ;;
  string) echo "[{\"id\":123,\"pid\":\"invalid\"}]" ;;
  missing) echo "[{\"id\":123}]" ;;
  null) echo "[{\"id\":123,\"pid\":null}]" ;;
esac
' | save $"($root)/bin/osascript"
        '#!/bin/sh
touch captured
' | save $"($root)/bin/screencapture"
        '#!/bin/sh
echo $$ > frame.pid
printf "window\t1000\t500\nButton\t0\t0\t100\t40\n"
exec sleep 30
' | save $"($root)/target/debug/examples/frames"
        ^chmod +x $"($root)/bin/cargo" $"($root)/bin/bunx" $"($root)/bin/osascript" $"($root)/bin/screencapture" $"($root)/target/debug/examples/frames"
        let result = (do { cd $root; with-env { PATH: ($env.PATH | prepend $"($root)/bin"), MOCK_OWNER: $mode } { ^nu $script --fig input.fig --wait 2sec } } | complete)
        assert ($result.exit_code != 0) $"($mode): unexpected success"
        let expected = if $mode == 'changed' { 'does not belong to the launched process' } else { 'invalid frame window lookup response' }
        assert ($result.stderr | str contains $expected) $"($mode): ($result.stderr)"
        let lookups = (open --raw $"($root)/lookup-count" | lines | length)
        assert equal $lookups (if $mode == 'changed' { 2 } else { 1 }) $"($mode): wrong number of lookups"
        assert (not ($"($root)/captured" | path exists)) $"($mode): screenshot was taken"
        let alive = (do { ^sh -c 'kill -0 "$(cat "$1")" 2>/dev/null' -- $"($root)/frame.pid" } | complete)
        assert ($alive.exit_code != 0) $"($mode): frame subprocess leaked"
        rm -rf $root
    }
}

# The shell stand-in below replaces only the PID-publishing wrapper, never the gpui process.
# Neither an absent nor a malformed handshake may trigger a window lookup or capture.
def "test design frame paths: missing or invalid handshake fails before lookup and cleans job" [] {
    for mode in ['missing' 'invalid' 'zero' 'negative'] {
        let root = (mktemp --directory)
        let script = ("scripts/compare-frames.nu" | path expand)
        let scripts = ("scripts" | path expand)
        mkdir $"($root)/bin" $"($root)/tmp"
        ^ln -s $scripts $"($root)/scripts"
        "fig" | save $"($root)/input.fig"
        '#!/bin/sh
exit 0
' | save $"($root)/bin/cargo"
        '#!/bin/sh
echo '{"Button":{"id":"b","w":100,"h":40}}'
' | save $"($root)/bin/bunx"
        '#!/bin/sh
echo $$ > wrapper.pid
case "$MOCK_HANDSHAKE" in
  missing) ;;
  invalid) printf "not-a-pid\n" > "$4" ;;
  zero) printf "0\n" > "$4" ;;
  negative) printf -- "-4\n" > "$4" ;;
esac
exec /bin/sleep 30
' | save $"($root)/bin/sh"
        '#!/bin/sh
touch lookup
' | save $"($root)/bin/osascript"
        '#!/bin/sh
touch captured
' | save $"($root)/bin/screencapture"
        ^chmod +x $"($root)/bin/cargo" $"($root)/bin/bunx" $"($root)/bin/sh" $"($root)/bin/osascript" $"($root)/bin/screencapture"
        let result = (do { cd $root; with-env {
            PATH: ($env.PATH | prepend $"($root)/bin")
            TMPDIR: $"($root)/tmp"
            MOCK_HANDSHAKE: $mode
        } { ^nu $script --fig input.fig --wait 1sec } } | complete)
        assert ($result.exit_code != 0) $"($mode): unexpected success"
        let expected = if $mode == 'missing' { 'frames process did not publish its PID' } else { 'invalid frames process PID' }
        assert ($result.stderr | str contains $expected) $"($mode): ($result.stderr)"
        assert (not ($"($root)/lookup" | path exists)) $"($mode): window lookup was attempted"
        assert (not ($"($root)/captured" | path exists)) $"($mode): screenshot was taken"
        let alive = (do { ^/bin/sh -c 'kill -0 "$(cat "$1")" 2>/dev/null' -- $"($root)/wrapper.pid" } | complete)
        assert ($alive.exit_code != 0) $"($mode): wrapper subprocess leaked"
        assert equal (ls -a $"($root)/tmp" | length) 0 $"($mode): handshake directory was not removed"
        rm -rf $root
    }
}

def "test design frame paths: unknown design preserves previous output" [] {
    let root = (mktemp --directory)
    let script = ("scripts/compare-frames.nu" | path expand)
    mkdir $"($root)/dist/compare/unknown"
    "keep" | save $"($root)/dist/compare/unknown/sentinel"
    "fig" | save $"($root)/input.fig"
    let result = (do { cd $root; ^nu $script --design unknown --fig input.fig } | complete)
    assert ($result.exit_code != 0)
    assert ($result.stderr | str contains 'unknown design')
    assert equal (open --raw $"($root)/dist/compare/unknown/sentinel") "keep"
    rm -rf $root
}

# Exercise both routes using stand-ins. The explicit probe must receive only selected cells.
def "test design frame paths: default and explicit probe routes" [] {
    let root = (mktemp --directory)
    let script = ("scripts/compare-frames.nu" | path expand)
    let scripts = ("scripts" | path expand)
    mkdir $"($root)/bin" $"($root)/target/debug/examples"
    ^ln -s $scripts $"($root)/scripts"
    "fig" | save $"($root)/input.fig"
    '{"Button":["Material / Button","Button","Variant=primary, State=idle"],"TextInput":["Material / Components","TextInput"]}' | save $"($root)/targets.json"
    '{"Button":["Material / Components","Button"],"TextInput":["Material / Components","TextInput"]}' | save $"($root)/generic-targets.json"
    '#!/bin/sh
if [ "$6" = size ]; then echo "2000 1000"; elif [ "$6" = probe ]; then cat "$8" > probe-manifest; fi
' | save $"($root)/bin/cargo"
    '#!/bin/sh
if [ "$MOCK_EXPLICIT" = 1 ]; then echo '{"targets":{"Button":{"id":"b","w":100,"h":40},"TextInput":{"id":"i","w":200,"h":40}},"errors":[]}'; else echo '{"Other":{"id":"o","w":100,"h":40},"Button":{"id":"b","w":100,"h":40}}'; fi
' | save $"($root)/bin/bunx"
    '#!/bin/sh
printf "[{\"id\":123,\"pid\":%s}]\n" "$(cat frame.pid)"
' | save $"($root)/bin/osascript"
    '#!/bin/sh
exit 0
' | save $"($root)/bin/screencapture"
    '#!/bin/sh
exit 0
' | save $"($root)/bin/magick"
    '#!/bin/sh
echo $$ > frame.pid
printf "%s" "$DODAI_FRAME_PILOT" > frame-pilot
printf "window\t1000\t500\nOther\t0\t0\t100\t40\nButton\t0\t50\t100\t40\nTextInput\t0\t100\t200\t40\n"
exec sleep 30
' | save $"($root)/target/debug/examples/frames"
    ^chmod +x $"($root)/bin/cargo" $"($root)/bin/bunx" $"($root)/bin/osascript" $"($root)/bin/screencapture" $"($root)/bin/magick" $"($root)/target/debug/examples/frames"
    let mock_env = { PATH: ($env.PATH | prepend $"($root)/bin") }
    let legacy = (do { cd $root; with-env $mock_env { ^nu $script --fig input.fig --wait 2sec --probe } } | complete)
    assert equal $legacy.exit_code 0 $legacy.stderr
    assert ((open --raw $"($root)/probe-manifest") | str contains 'Other')
    assert equal (open --raw $"($root)/frame-pilot") ''
    let explicit = (do { cd $root; with-env ($mock_env | merge {MOCK_EXPLICIT: '1'}) { ^nu $script --fig input.fig --targets-json targets.json --wait 2sec --probe } } | complete)
    assert equal $explicit.exit_code 0 $explicit.stderr
    assert equal (open --raw $"($root)/frame-pilot") 'material'
    let selected = (open --raw $"($root)/probe-manifest")
    assert (not ($selected | str contains 'Other'))
    assert ($selected | str contains 'Button')
    assert ($selected | str contains 'TextInput')
    let generic = (do { cd $root; with-env ($mock_env | merge {MOCK_EXPLICIT: '1'}) { ^nu $script --fig input.fig --targets-json generic-targets.json --wait 2sec --probe } } | complete)
    assert equal $generic.exit_code 0 $generic.stderr
    assert equal (open --raw $"($root)/frame-pilot") ''
    rm -rf $root
}

def "test design frame paths: target resolution failure preserves previous output" [] {
    let root = (mktemp --directory)
    let script = ("scripts/compare-frames.nu" | path expand)
    let scripts = ("scripts" | path expand)
    mkdir $"($root)/bin" $"($root)/dist/compare/material"
    ^ln -s $scripts $"($root)/scripts"
    "keep" | save $"($root)/dist/compare/material/sentinel"
    "fig" | save $"($root)/input.fig"
    '{"Button":["Material / Button","Missing"]}' | save $"($root)/targets.json"
    '#!/bin/sh
echo '{"targets":{},"errors":["missing Button"]}'
' | save $"($root)/bin/bunx"
    ^chmod +x $"($root)/bin/bunx"
    let result = (do { cd $root; with-env { PATH: ($env.PATH | prepend $"($root)/bin") } { ^nu $script --fig input.fig --targets-json targets.json } } | complete)
    assert ($result.exit_code != 0)
    assert ($result.stderr | str contains 'missing Button')
    assert equal (open --raw $"($root)/dist/compare/material/sentinel") "keep"
    rm -rf $root
}

def "test design frame paths: missing window cleans frame process" [] {
    let root = (mktemp --directory)
    let script = ("scripts/compare-frames.nu" | path expand)
    let scripts = ("scripts" | path expand)
    mkdir $"($root)/bin" $"($root)/target/debug/examples"
    ^ln -s $scripts $"($root)/scripts"
    "fig" | save $"($root)/input.fig"
    '#!/bin/sh
exit 0
' | save $"($root)/bin/cargo"
    '#!/bin/sh
echo '{"Button":{"id":"b","w":100,"h":40}}'
' | save $"($root)/bin/bunx"
    '#!/bin/sh
echo "[]"
' | save $"($root)/bin/osascript"
    '#!/bin/sh
echo $$ > frame.pid
printf "window\t1000\t500\n"
exec sleep 30
' | save $"($root)/target/debug/examples/frames"
    ^chmod +x $"($root)/bin/cargo" $"($root)/bin/bunx" $"($root)/bin/osascript" $"($root)/target/debug/examples/frames"
    let result = (do { cd $root; with-env { PATH: ($env.PATH | prepend $"($root)/bin") } { ^nu $script --fig input.fig --wait 1sec } } | complete)
    assert ($result.exit_code != 0)
    assert ($result.stderr | str contains 'no window') $result.stderr
    let alive = (do { ^sh -c 'kill -0 "$(cat "$1")" 2>/dev/null' -- $"($root)/frame.pid" } | complete)
    assert ($alive.exit_code != 0) 'frame subprocess leaked after window timeout'
    rm -rf $root
}

def main [] { run-tests }
