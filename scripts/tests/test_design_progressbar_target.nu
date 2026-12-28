#!/usr/bin/env nu
use std/assert
use runner.nu *

# A same-name text caption must never be treated as the drawable target.
def "test design progressbar target: exact path ignores captions and rejects duplicate drawable" [] {
    let js = '
const fs = require("fs"), assert = require("assert");
const targets = JSON.parse(fs.readFileSync("scripts/design/material-progressbar-targets.json", "utf8"));
assert.deepStrictEqual(targets, {ProgressBar:["Material / Components", "ProgressBar"]});
const code = fs.readFileSync("scripts/design/frame-ids.js", "utf8")
  .replaceAll("PAGE", "Material / Components")
  .replace("/*TARGETS*/null", JSON.stringify(JSON.stringify(targets)));
const bar = {name:"ProgressBar",type:"FRAME",id:"bar",width:220,height:4,children:[]};
const caption = {name:"ProgressBar",type:"TEXT",id:"caption",width:220,height:20};
const page = {name:"Material / Components",type:"PAGE",children:[caption,bar]};
const figma = {root:{children:[page]}};
const run = () => new Function("figma", code)(figma);
const pass = () => {
  const result = run();
  assert.deepStrictEqual(result.errors, []);
  assert.deepStrictEqual({...result.targets}, {ProgressBar:{id:"bar",w:220,h:4}});
};
pass();
bar.name = "not ProgressBar";
assert(run().errors.some(error => error.includes("matched 0 nodes")));
bar.name = "ProgressBar"; pass();
page.children.push({...bar,id:"duplicate"});
assert(run().errors.some(error => error.includes("matched 2 nodes")));
page.children.pop(); pass();
';
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0 $result.stderr
}

def main [] { run-tests }
