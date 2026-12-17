#!/usr/bin/env nu
# Regression tests for design-file variable identity verification.
use std/assert
use runner.nu *
use ../lib/design_verify.nu [token-paths variable-differences capture-scale component-page]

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

def "test design compare: component page uses system id, not display title" [] {
    assert equal (component-page swiss) "Swiss / Components"
    assert equal (component-page neobrutalism) "Neobrutalism / Components"
    assert error { component-page "missing" }
}

def "test design compare: rectangle components are exported not captions" [] {
    let js = 'const fs = require("fs"); const src = fs.readFileSync("scripts/design/frame-ids.js", "utf8").replace("PAGE", "Components"); const node = (type,id) => ({name:"Divider",type,id,width:200,height:1}); const figma = {root:{children:[{name:"Components",children:[node("RECTANGLE","shape"),node("TEXT","caption")]}]}}; const result = new Function("figma",src)(figma); if (result.Divider?.id !== "shape") process.exit(1);'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: loading geometry detects regressions" [] {
    let js = 'const fs=require("fs"); const check=new Function("figma",fs.readFileSync("scripts/design/check-loading.js","utf8")); const make=(system)=>{const s={name:"Skeleton",type:"FRAME",width:200,height:14}; const i={name:"IndeterminateBar",type:"FRAME",width:220,height:10,children:[{type:"FRAME",width:66,height:10,x:34.1}]}; const p={name:"ProgressBar",type:"FRAME",width:220,height:system==="Material"?4:6,children:system==="Cyberpunk"?[{type:"FRAME",width:140,height:6},...Array.from({length:9},(_,j)=>({type:"RECTANGLE",width:3,height:6,x:22*(j+1)}))]:[]}; return {name:system+" / Components",children:[s,i,p]}}; const figma={root:{children:["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"].map(make)}}; if(check(figma).length) process.exit(1); figma.root.children[0].children[2].children.pop(); if(!check(figma).some(e=>e.includes("separators"))) process.exit(2); figma.root.children[1].children[1].children[0].x=0; if(!check(figma).some(e=>e.includes("IndeterminateBar"))) process.exit(3);'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: classic segmented rejects tonal check and missing fill" [] {
    let js = 'const fs=require("fs"); const check=new Function("figma",fs.readFileSync("scripts/design/check-segmented.js","utf8")); const make=system=>({name:system+" / Components",children:[{name:"Segmented",type:"FRAME",children:["Day","Week","Month"].map((s,i)=>({type:"FRAME",fills:i===0?[{}]:[],children:[{type:"TEXT",characters:s}]}))}]}); const figma={root:{children:[make("Dodai"),make("Swiss"),make("Cyberpunk")]}}; if(check(figma).length) process.exit(1); figma.root.children[1].children[0].children[0].children.push({type:"FRAME"}); if(!check(figma).some(e=>e.startsWith("Swiss"))) process.exit(2); figma.root.children[0].children[0].children[0].fills=[]; if(!check(figma).some(e=>e.startsWith("Dodai"))) process.exit(3);'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: kbd fixture detects wrong geometry and bindings" [] {
    let js = 'const fs=require("fs"); const check=new Function("figma",fs.readFileSync("scripts/design/check-kbd.js","utf8")); const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"]; const collections=systems.map(s=>({name:s.toLowerCase(),id:s,defaultModeId:"base"})); const data={"shape/radius":5,"shape/chamfer":0,"shape/chamfered-corners":"0000","size/chip-height":22,"size/chip-pad":6,"font/size/xs":11,"shape/border-width":1,"color/surface-raised":0,"color/border-strong":0,"color/text-muted":0}; const vars=collections.flatMap(c=>Object.entries(data).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}}))); const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}]; const page=s=>({name:s+" / Components",children:[{name:"Kbd",type:"FRAME",height:22,paddingLeft:6,paddingRight:6,cornerRadius:5,strokeWeight:1,fills:paint(s,"color/surface-raised"),strokes:paint(s,"color/border-strong"),children:[{type:"TEXT",characters:"⌘ K",fontSize:11,fills:paint(s,"color/text-muted")}]}]}); const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(page)}}; if(check(figma).length) process.exit(1); figma.root.children[0].children[0].height=20; if(!check(figma).some(e=>e.startsWith("Cyberpunk"))) process.exit(2); figma.root.children[1].children[0].children[0].fills=paint("Dodai","color/surface-raised"); if(!check(figma).some(e=>e.startsWith("Dodai"))) process.exit(3); const cyber=figma.root.children[0].children[0]; cyber.height=22; vars.find(v=>v.id==="Cyberpunkshape/chamfer").valuesByMode.base=16; vars.find(v=>v.id==="Cyberpunkshape/chamfered-corners").valuesByMode.base="0010"; if(!check(figma).some(e=>e.startsWith("Cyberpunk"))) process.exit(4); cyber.children.push({type:"VECTOR",strokeWeight:1,fills:paint("Cyberpunk","color/surface-raised"),strokes:paint("Cyberpunk","color/border-strong")}); if(check(figma).some(e=>e.startsWith("Cyberpunk"))) process.exit(5);'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: text and solid tag fixtures detect regressions" [] {
    let js = '
const fs = require("fs");
const check = new Function("figma", fs.readFileSync("scripts/design/check-text-tag.js", "utf8"));
const systems = ["Cyberpunk", "Dodai", "Material", "Neobrutalism", "Swiss"];
const collections = systems.map(s => ({name:s, id:s, defaultModeId:"base"}));
const data = {"font/size/xxl":36, "font/size/sm":13, "font/size/xs":11, "font/label-case":"uppercase", "space/sm":8, "space/xs":4, "color/text":0, "color/text-muted":0, "color/info":0, "color/success":0, "color/warning":0, "color/danger":0, "color/on-info-solid":0, "color/on-success-solid":0, "color/on-warning-solid":0, "color/on-danger-solid":0, "shape/tag-corner-tl":"square", "shape/tag-corner-tr":"square", "shape/tag-corner-br":"square", "shape/tag-corner-bl":"square"};
const vars = collections.flatMap(c => Object.entries(data).map(([name,value]) => ({name, id:c.id+name, variableCollectionId:c.id, valuesByMode:{base:value}})));
const paint = (s,n) => [{boundVariables:{color:{id:s+n}}}];
const text = (s,characters,fontSize,color,upper=false) => ({type:"TEXT", characters, fontSize, textCase:upper?"UPPER":"ORIGINAL", lineHeight:{unit:"PERCENT",value:(1+Math.sqrt(5))*50}, fills:paint(s,color)});
const page = s => ({name:s+" / Components",children:[
  {type:"FRAME",name:"Heading / Text / Label",itemSpacing:0,children:[text(s,"Heading",36,"color/text",true),text(s,"Body text",13,"color/text",true),text(s,"Label",13,"color/text-muted"),text(s,"Mono 0x2A",13,"color/text")]},
  {type:"FRAME",name:"Mono / Muted",itemSpacing:0,children:[text(s,"fn main()",13,"color/text"),text(s,"muted caption",13,"color/text-muted")]},
  {type:"FRAME",name:"Tag",children:["info","success","warning","danger"].map((tone,i)=>({type:"FRAME",paddingLeft:8,paddingRight:8,paddingTop:2,paddingBottom:2,fills:paint(s,"color/"+tone),children:[text(s,["Info","Done","Wait","Error"][i],11,"color/on-"+tone+"-solid",true)]}))}
]});
const figma = {variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(page)}};
if (check(figma).length) process.exit(1);
figma.root.children[0].children[1].children[1].fontSize=12;
if (!check(figma).some(e=>e.startsWith("Cyberpunk") && e.includes("text fixture"))) process.exit(2);
figma.root.children[1].children[2].children[0].paddingLeft=7;
if (!check(figma).some(e=>e.startsWith("Dodai") && e.includes("tag fixture"))) process.exit(3);
vars.find(v=>v.id==="Materialshape/tag-corner-br").valuesByMode.base="cut:6";
if (!check(figma).some(e=>e.startsWith("Material") && e.includes("tag fixture"))) process.exit(4);
figma.root.children[4].children[2].children[2].children[0].fills=paint("Swiss","color/text");
if (!check(figma).some(e=>e.startsWith("Swiss") && e.includes("tag fixture"))) process.exit(5);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design verify: workflow test jobs install node before running tests" [] {
    for host in [.github .forgejo] {
        for entry in [{file: ci, job: nu-tests}, {file: release, job: gate}, {file: deps-update, job: update}] {
            let path = $"($host)/workflows/($entry.file).yml"
            let steps = (open --raw $path | from yaml | get jobs | get $entry.job | get steps | enumerate)
            let node = ($steps | where { |s| ($s.item | get -o uses) == "actions/setup-node@v4" } | get index)
            let tests = ($steps | where { |s| ($s.item | get -o run | default "" | str contains "nu scripts/tests/run_all.nu") } | get index)
            assert equal ($node | length) 1
            assert equal ($tests | length) 1
            assert (($node | first) < ($tests | first))
        }
    }
}

def "test design build: badge geometry, fill, ink and outline follow the count kit" [] {
    let js = '
const fs = require("fs");
const check = new Function("figma", fs.readFileSync("scripts/design/check-badge.js", "utf8"));
const systems = ["Cyberpunk", "Dodai", "Material", "Neobrutalism", "Swiss"];
const tones = ["info", "success", "warning", "danger"];
// Per-design tokens. `border` is the exported outline alpha (Cyberpunk and Swiss draw one, Dodai and
// Material none). Cyberpunk cuts its bottom-right corner, Dodai, Material and Neo are pills, Swiss is square.
const tok = {
  Cyberpunk: {"size/badge-min": 18, "size/chip-pad": 6, "font/size/xs": 11, "shape/chamfer": 16, "shape/chamfered-corners": "0010", "shape/radius": 0, "shape/border-width": 2, border: 1},
  Dodai: {"size/badge-min": 18, "size/chip-pad": 6, "font/size/xs": 11, "shape/chamfer": 0, "shape/chamfered-corners": "0000", "shape/radius": 16, "shape/border-width": 1, border: 0},
  Material: {"size/badge-min": 18, "size/chip-pad": 6, "font/size/xs": 11, "shape/chamfer": 0, "shape/chamfered-corners": "0000", "shape/radius": 12, "shape/border-width": 1, border: 0},
  Neobrutalism: {"size/badge-min": 18, "size/chip-pad": 6, "font/size/xs": 12, "shape/chamfer": 0, "shape/chamfered-corners": "0000", "shape/radius": 5, "shape/border-width": 2, border: 1},
  Swiss: {"size/badge-min": 18, "size/chip-pad": 6, "font/size/xs": 11, "shape/chamfer": 0, "shape/chamfered-corners": "0000", "shape/radius": 0, "shape/border-width": 1, border: 1}
};
const color = (a) => ({r: 0, g: 0, b: 0, a});
const collections = systems.map(s => ({name: s, id: s, defaultModeId: "base"}));
const vars = systems.flatMap(s => [
  ...Object.entries(tok[s]).filter(([k]) => k !== "border").map(([name, v]) => ({name, id: s + name, variableCollectionId: s, valuesByMode: {base: v}})),
  ...tones.flatMap(t => [
    {name: "kit/count-" + t + "-bg", id: s + "kit/count-" + t + "-bg", variableCollectionId: s, valuesByMode: {base: color(1)}},
    {name: "kit/count-" + t + "-fg", id: s + "kit/count-" + t + "-fg", variableCollectionId: s, valuesByMode: {base: color(1)}},
    {name: "kit/count-" + t + "-border", id: s + "kit/count-" + t + "-border", variableCollectionId: s, valuesByMode: {base: color(tok[s].border)}}
  ]),
  {name: "color/info", id: s + "color/info", variableCollectionId: s, valuesByMode: {base: color(1)}},
  {name: "color/on-info-solid", id: s + "color/on-info-solid", variableCollectionId: s, valuesByMode: {base: color(1)}}
]);
const paint = (s, n) => [{boundVariables: {color: {id: s + n}}}];
const badge = (s, title) => {
  const t = title.toLowerCase(), k = tok[s], corners = k["shape/chamfered-corners"];
  const w = 25, h = k["size/badge-min"];
  const chamfered = k["shape/chamfer"] > 0 && corners.includes("1");
  const fill = paint(s, "kit/count-" + t + "-bg");
  const stroke = k.border > 0 ? paint(s, "kit/count-" + t + "-border") : [];
  const cut = Math.min(k["shape/chamfer"], Math.min(w, h) / 3);
  const [tl, tr, br, bl] = [0, 1, 2, 3].map(i => corners[i] === "1" ? cut : 0);
  const node = {name: "Tone=" + title, type: "COMPONENT", width: w, height: h, layoutSizingHorizontal: "HUG", minWidth: h,
    paddingLeft: k["size/chip-pad"], paddingRight: k["size/chip-pad"], cornerRadius: 0, fills: [], strokes: [],
    children: [{type: "TEXT", characters: "12", fontSize: k["font/size/xs"], fills: paint(s, "kit/count-" + t + "-fg")}]};
  if (chamfered) {
    node.children.unshift({type: "VECTOR", width: w, height: h, fills: fill, strokes: stroke, strokeWeight: k["shape/border-width"], strokeAlign: "INSIDE",
      vectorPaths: [{data: `M${tl} 0L${w - tr} 0L${w} ${tr}L${w} ${h - br}L${w - br} ${h}L${bl} ${h}L0 ${h - bl}L0 ${tl}Z`}]});
  } else {
    node.cornerRadius = k["shape/radius"] > 0 ? h / 2 : 0;
    Object.assign(node, {fills: fill, strokes: stroke, strokeWeight: k["shape/border-width"], strokeAlign: "INSIDE"});
  }
  return node;
};
const page = s => ({name: s + " / Feedback", children: [{name: "Badge", type: "COMPONENT_SET", children: ["Info", "Success", "Warning", "Danger"].map(x => badge(s, x))}]});
const figma = {variables: {getLocalVariableCollections: () => collections, getLocalVariables: () => vars}, root: {children: systems.map(page)}};
if (check(figma).length) process.exit(1);
const set = i => figma.root.children[i].children[0];
const first = i => set(i).children[0];
first(1).fills = paint("Dodai", "color/info");
if (!check(figma).some(e => e.startsWith("Dodai"))) process.exit(2);
first(1).fills = paint("Dodai", "kit/count-info-bg");
first(2).children[0].fills = paint("Material", "color/on-info-solid");
if (!check(figma).some(e => e.startsWith("Material"))) process.exit(3);
first(2).children[0].fills = paint("Material", "kit/count-info-fg");
first(3).strokes = [];
if (!check(figma).some(e => e.startsWith("Neobrutalism"))) process.exit(4);
first(3).strokes = paint("Neobrutalism", "kit/count-info-border");
first(0).children[0].strokeWeight = 1;
if (!check(figma).some(e => e.startsWith("Cyberpunk"))) process.exit(5);
first(0).children[0].strokeWeight = 2;
first(2).strokes = paint("Material", "kit/count-info-border");
if (!check(figma).some(e => e.startsWith("Material"))) process.exit(6);
first(2).strokes = [];
first(4).cornerRadius = 9;
if (!check(figma).some(e => e.startsWith("Swiss"))) process.exit(7);
first(4).cornerRadius = 0;
first(1).layoutSizingHorizontal = "FIXED";
if (!check(figma).some(e => e.startsWith("Dodai"))) process.exit(8);
first(1).layoutSizingHorizontal = "HUG";
set(0).children[0].children = set(0).children[0].children.filter(n => n.type !== "VECTOR");
if (!check(figma).some(e => e.startsWith("Cyberpunk"))) process.exit(9);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: chip geometry, label and colours follow the gpui chip at rest" [] {
    let js = '
const fs = require("fs");
const check = new Function("figma", fs.readFileSync("scripts/design/check-chip.js", "utf8"));
const systems = ["Cyberpunk", "Dodai", "Material", "Neobrutalism", "Swiss"];
const tones = ["on", "off"];
const PHI = (1 + Math.sqrt(5)) * 50;
// gpui at rest, per design: height (control × 0.7, or 32 when tonal), the corner geometry (a cut polygon
// or a radius), the label style and the outline alpha per state. Cyberpunk cuts its bottom-right corner
// by min(16, h / 3); Dodai, Neo-Brutalism are pills at h / 2; Swiss is square; Material (tonal) takes
// its role-table corners (round 8).
const geom = {
  Cyberpunk: {control: 48, tonal: false, h: 48 * 0.7, cuts: [0, 0, Math.min(16, 48 * 0.7 / 3), 0], radius: 0, sm: 8, font: 13, bw: 2, on: 1, off: 1, chamfer: 16, bits: "0010", radiusTok: 0, role: ["square", "square", "cut:16", "square"]},
  Dodai: {control: 48, tonal: false, h: 48 * 0.7, cuts: null, radius: 48 * 0.7 / 2, sm: 12, font: 13, bw: 1, on: 0, off: 0, chamfer: 0, bits: "0000", radiusTok: 16, role: ["round:8", "round:8", "round:8", "round:8"]},
  Material: {control: 40, tonal: true, h: 32, cuts: null, radius: 8, sm: 8, font: 13, bw: 1, on: 0, off: 1, chamfer: 0, bits: "0000", radiusTok: 12, role: ["round:8", "round:8", "round:8", "round:8"]},
  Neobrutalism: {control: 40, tonal: false, h: 28, cuts: null, radius: 14, sm: 8, font: 14, bw: 2, on: 1, off: 1, chamfer: 0, bits: "0000", radiusTok: 5, role: ["square", "square", "square", "square"]},
  Swiss: {control: 40, tonal: false, h: 28, cuts: null, radius: 0, sm: 8, font: 13, bw: 1, on: 1, off: 1, chamfer: 0, bits: "0000", radiusTok: 0, role: ["square", "square", "square", "square"]}
};
const color = (a) => ({r: 0, g: 0, b: 0, a});
const collections = systems.map(s => ({name: s, id: s, defaultModeId: "base"}));
const vars = systems.flatMap(s => {
  const g = geom[s];
  const nums = {"shape/control-height": g.control, "space/sm": g.sm, "space/md": 16, "font/size/sm": g.font, "shape/border-width": g.bw, "shape/chamfer": g.chamfer, "shape/radius": g.radiusTok};
  return [
    ...Object.entries(nums).map(([name, v]) => ({name, id: s + name, variableCollectionId: s, valuesByMode: {base: v}})),
    {name: "look/tonal", id: s + "look/tonal", variableCollectionId: s, valuesByMode: {base: g.tonal}},
    {name: "font/label-case", id: s + "font/label-case", variableCollectionId: s, valuesByMode: {base: s === "Cyberpunk" ? "uppercase" : "none"}},
    {name: "shape/chamfered-corners", id: s + "shape/chamfered-corners", variableCollectionId: s, valuesByMode: {base: g.bits}},
    ...["tl", "tr", "br", "bl"].map((q, i) => ({name: "shape/chip-corner-" + q, id: s + "shape/chip-corner-" + q, variableCollectionId: s, valuesByMode: {base: g.role[i]}})),
    ...tones.flatMap(st => [
      {name: "kit/chip-" + st + "-bg", id: s + "kit/chip-" + st + "-bg", variableCollectionId: s, valuesByMode: {base: color(1)}},
      {name: "kit/chip-" + st + "-fg", id: s + "kit/chip-" + st + "-fg", variableCollectionId: s, valuesByMode: {base: color(1)}},
      {name: "kit/chip-" + st + "-border", id: s + "kit/chip-" + st + "-border", variableCollectionId: s, valuesByMode: {base: color(g[st])}}
    ]),
    {name: "color/primary", id: s + "color/primary", variableCollectionId: s, valuesByMode: {base: color(1)}}
  ];
});
const paint = (s, n) => [{boundVariables: {color: {id: s + n}}}];
const chip = (s, st) => {
  const g = geom[s], w = 80, h = g.h, outlined = g[st] > 0;
  const fill = paint(s, "kit/chip-" + st + "-bg");
  const stroke = outlined ? paint(s, "kit/chip-" + st + "-border") : [];
  const label = {type: "TEXT", characters: "Filter", textCase: s === "Cyberpunk" ? "UPPER" : "ORIGINAL", fontSize: g.tonal ? 14 : g.font, fills: paint(s, "kit/chip-" + st + "-fg"),
    lineHeight: g.tonal ? {unit: "PIXELS", value: 20} : {unit: "PERCENT", value: PHI},
    letterSpacing: g.tonal ? {unit: "PIXELS", value: 0.1} : {unit: "PERCENT", value: 0}};
  const node = {name: "Selected=" + (st === "on" ? "true" : "false"), type: "COMPONENT", width: w, height: h,
    layoutSizingHorizontal: "HUG", layoutSizingVertical: "FIXED", itemSpacing: g.sm,
    paddingLeft: 16, paddingRight: 16, paddingTop: 0, paddingBottom: 0,
    cornerRadius: 0, fills: [], strokes: [], children: [label]};
  if (g.cuts) {
    const [tl, tr, br, bl] = g.cuts;
    node.children.unshift({type: "VECTOR", width: w, height: h, fills: fill, strokes: stroke, strokeWeight: g.bw, strokeAlign: "INSIDE",
      vectorPaths: [{data: `M${tl} 0L${w - tr} 0L${w} ${tr}L${w} ${h - br}L${w - br} ${h}L${bl} ${h}L0 ${h - bl}L0 ${tl}Z`}]});
  } else {
    Object.assign(node, {cornerRadius: g.radius, fills: fill, strokes: stroke, strokeWeight: g.bw, strokeAlign: "INSIDE"});
  }
  return node;
};
const page = s => ({name: s + " / Feedback", children: [{name: "Chip", type: "COMPONENT_SET", children: [chip(s, "off"), chip(s, "on")]}]});
const figma = {variables: {getLocalVariableCollections: () => collections, getLocalVariables: () => vars}, root: {children: systems.map(page)}};
if (check(figma).length) process.exit(1);
const set = i => figma.root.children[i].children[0];
const off = i => set(i).children[0];
const on = i => set(i).children[1];
const v = name => vars.find(x => x.id === name);
on(1).height = 22;
if (!check(figma).some(e => e.startsWith("Dodai"))) process.exit(2);
on(1).height = 48 * 0.7;
off(2).children[0].fontSize = 13;
if (!check(figma).some(e => e.startsWith("Material"))) process.exit(3);
off(2).children[0].fontSize = 14;
off(0).children = off(0).children.filter(n => n.type !== "VECTOR");
if (!check(figma).some(e => e.startsWith("Cyberpunk"))) process.exit(4);
off(0).children = [off(0).children[0]];
off(0).children.unshift({type: "VECTOR", width: 80, height: 48 * 0.7, fills: paint("Cyberpunk", "kit/chip-off-bg"), strokes: paint("Cyberpunk", "kit/chip-off-border"), strokeWeight: 2, strokeAlign: "INSIDE", vectorPaths: [{data: `M0 0L80 0L80 0L80 22.4L68.8 33.6L0 33.6L0 33.6L0 0Z`}]});
off(4).cornerRadius = 14;
if (!check(figma).some(e => e.startsWith("Swiss"))) process.exit(5);
off(4).cornerRadius = 0;
on(1).paddingLeft = 6;
if (!check(figma).some(e => e.startsWith("Dodai"))) process.exit(6);
on(1).paddingLeft = 16;
off(2).cornerRadius = 16;
if (!check(figma).some(e => e.startsWith("Material"))) process.exit(7);
off(2).cornerRadius = 8;
on(3).layoutSizingHorizontal = "FIXED";
if (!check(figma).some(e => e.startsWith("Neobrutalism"))) process.exit(8);
on(3).layoutSizingHorizontal = "HUG";
on(1).children[0].lineHeight = {unit: "PIXELS", value: 20};
if (!check(figma).some(e => e.startsWith("Dodai"))) process.exit(9);
on(1).children[0].lineHeight = {unit: "PERCENT", value: PHI};
on(1).fills = paint("Dodai", "color/primary");
if (!check(figma).some(e => e.startsWith("Dodai"))) process.exit(10);
on(1).fills = paint("Dodai", "kit/chip-on-bg");
v("Dodaikit/chip-on-border").valuesByMode.dark = color(1);
if (!check(figma).some(e => e.startsWith("Dodai"))) process.exit(11);
delete v("Dodaikit/chip-on-border").valuesByMode.dark;
off(3).children[0].letterSpacing = {unit: "PIXELS", value: 0.5};
if (!check(figma).some(e => e.startsWith("Neobrutalism"))) process.exit(12);
off(0).children[1].textCase = "ORIGINAL";
if (!check(figma).some(e => e.startsWith("Cyberpunk"))) process.exit(13);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: alert geometry, type and ink follow gpui tokens" [] {
    let js = '
const fs = require("fs");
const check = new Function("figma", fs.readFileSync("scripts/design/check-alert.js", "utf8"));
const systems = ["Cyberpunk", "Dodai", "Material", "Neobrutalism", "Swiss"];
const tones = ["info", "success", "warning", "danger"];
// Per-design token values; the ink differs per tone where the design says so (Neobrutalism danger).
const tok = {
  Cyberpunk: {"space/xs": 4, "space/sm": 8, "space/md": 16, "size/icon-sm": 18, "font/size/md": 15, "font/size/sm": 13, ink: {info: 1, success: 1, warning: 1, danger: 1}},
  Dodai: {"space/xs": 8, "space/sm": 12, "space/md": 16, "size/icon-sm": 18, "font/size/md": 15, "font/size/sm": 13, ink: {info: 1, success: 1, warning: 1, danger: 1}},
  Material: {"space/xs": 4, "space/sm": 8, "space/md": 16, "size/icon-sm": 18, "font/size/md": 14, "font/size/sm": 13, ink: {info: 1, success: 1, warning: 1, danger: 1}},
  Neobrutalism: {"space/xs": 4, "space/sm": 8, "space/md": 16, "size/icon-sm": 18, "font/size/md": 16, "font/size/sm": 14, ink: {info: 1, success: 1, warning: 1, danger: 0}},
  Swiss: {"space/xs": 4, "space/sm": 8, "space/md": 16, "size/icon-sm": 18, "font/size/md": 15, "font/size/sm": 13, ink: {info: 1, success: 1, warning: 1, danger: 1}}
};
const collections = systems.map(s => ({name: s, id: s, defaultModeId: "base"}));
const vars = systems.flatMap(s => [
  ...Object.entries(tok[s]).filter(([k]) => k !== "ink").map(([name, v]) => ({name, id: s + name, variableCollectionId: s, valuesByMode: {base: v}})),
  ...tones.map(t => ({name: "kit/alert-" + t + "-fg", id: s + "kit/alert-" + t + "-fg", variableCollectionId: s, valuesByMode: {base: tok[s].ink[t]}})),
  {name: "font/label-case", id: s + "case", variableCollectionId: s, valuesByMode: {base: s === "Cyberpunk" ? "uppercase" : "none"}}
]);
const paint = (s, n) => [{boundVariables: {color: {id: s + n}}}];
const t = (s, tone, characters, fontSize, opacity) => ({type: "TEXT", characters, fontSize, opacity, textCase: s === "Cyberpunk" && characters.endsWith(" title") ? "UPPER" : "ORIGINAL", fills: paint(s, "kit/alert-" + tone + "-fg")});
const alert = (s, title) => {
  const tone = title.toLowerCase();
  return {name: "Tone=" + title, type: "COMPONENT", width: 320, layoutSizingHorizontal: "FIXED", layoutSizingVertical: "HUG", counterAxisAlignItems: "MIN", itemSpacing: tok[s]["space/md"], paddingLeft: tok[s]["space/md"], paddingRight: tok[s]["space/md"], paddingTop: tok[s]["space/sm"] + 2, paddingBottom: tok[s]["space/sm"] + 2, children: [
    {name: "Icon", type: "FRAME", width: tok[s]["size/icon-sm"] + tok[s]["space/xs"] / 2, height: tok[s]["size/icon-sm"]},
    {type: "FRAME", children: [t(s, tone, title + " title", tok[s]["font/size/md"]), t(s, tone, "Message body", tok[s]["font/size/sm"], 0.85)]}
  ]};
};
const page = s => ({name: s + " / Feedback", children: [{name: "Alert", type: "COMPONENT_SET", children: ["Info", "Success", "Warning", "Danger"].map(x => alert(s, x))}]});
const figma = {variables: {getLocalVariableCollections: () => collections, getLocalVariables: () => vars}, root: {children: systems.map(page)}};
if (check(figma).length) process.exit(1);
const dodai = figma.root.children[1].children[0].children[0];
dodai.paddingTop = 10;
if (!check(figma).some(e => e.startsWith("Dodai"))) process.exit(2);
dodai.paddingTop = 14;
const neo = figma.root.children[3].children[0].children[0].children[1].children[0];
neo.fontSize = 15;
if (!check(figma).some(e => e.startsWith("Neobrutalism"))) process.exit(3);
neo.fontSize = 16;
const material = figma.root.children[2].children[0].children[0];
material.layoutSizingVertical = "FIXED";
if (!check(figma).some(e => e.startsWith("Material"))) process.exit(4);
material.layoutSizingVertical = "HUG";
const swiss = figma.root.children[4].children[0].children[0].children[0];
swiss.width = 18;
if (!check(figma).some(e => e.startsWith("Swiss"))) process.exit(5);
swiss.width = 20;
figma.root.children[0].children[0].children[0].children[1].children[1].opacity = 1;
if (!check(figma).some(e => e.startsWith("Cyberpunk"))) process.exit(6);
dodai.layoutSizingHorizontal = "HUG";
if (!check(figma).some(e => e.startsWith("Dodai"))) process.exit(7);
dodai.layoutSizingHorizontal = "FIXED";
// Neobrutalism danger ink is #000 there, not palette.text: a title on color/text instead of the tone ink must fail.
const danger = figma.root.children[3].children[0].children[3];
const dangerTitle = danger.children[1].children[0];
dangerTitle.fills = paint("Neobrutalism", "color/text");
if (!check(figma).some(e => e.startsWith("Neobrutalism"))) process.exit(8);
dangerTitle.fills = paint("Neobrutalism", "kit/alert-danger-fg");
figma.root.children[0].children[0].children[0].children[1].children[0].textCase = "ORIGINAL";
if (!check(figma).some(e => e.startsWith("Cyberpunk"))) process.exit(9);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: avatar tile and status dot follow the gpui avatar" [] {
    let js = '
const fs = require("fs");
const check = new Function("figma", fs.readFileSync("scripts/design/check-avatar.js", "utf8"));
const systems = ["Cyberpunk", "Dodai", "Material", "Neobrutalism", "Swiss"];
// gpui at 36 px with a 11 px status dot: the flat shape of each (Cyberpunk cuts the bottom-right corner by
// min(16, size / 3); the others are circles at half the size, or square on Swiss), the border width and
// `spacing.xs` (the dot hangs half of it outside the tile).
const geom = {
  Cyberpunk: {bw: 2, xs: 4, chamfer: 16, bits: "0010", radius: 0, tileCut: [0, 0, 12, 0], tileR: 0, dotCut: [0, 0, 11 / 3, 0], dotR: 0},
  Dodai: {bw: 1, xs: 8, chamfer: 0, bits: "0000", radius: 16, tileCut: null, tileR: 18, dotCut: null, dotR: 5.5},
  Material: {bw: 1, xs: 4, chamfer: 0, bits: "0000", radius: 12, tileCut: null, tileR: 18, dotCut: null, dotR: 5.5},
  Neobrutalism: {bw: 2, xs: 4, chamfer: 0, bits: "0000", radius: 5, tileCut: null, tileR: 18, dotCut: null, dotR: 5.5},
  Swiss: {bw: 1, xs: 4, chamfer: 0, bits: "0000", radius: 0, tileCut: null, tileR: 0, dotCut: null, dotR: 0}
};
const color = (a) => ({r: 0, g: 0, b: 0, a});
const collections = systems.map(s => ({name: s, id: s, defaultModeId: "base"}));
const vars = systems.flatMap(s => {
  const g = geom[s];
  const nums = {"shape/border-width": g.bw, "space/xs": g.xs, "size/status-dot": 11, "shape/chamfer": g.chamfer, "shape/radius": g.radius};
  return [
    ...Object.entries(nums).map(([name, v]) => ({name, id: s + name, variableCollectionId: s, valuesByMode: {base: v}})),
    {name: "shape/chamfered-corners", id: s + "shape/chamfered-corners", variableCollectionId: s, valuesByMode: {base: g.bits}},
    ...["color/primary", "color/success", "color/surface", "color/text"].map(name => ({name, id: s + name, variableCollectionId: s, valuesByMode: {base: color(1)}}))
  ];
});
const paint = (s, n, op = 1) => [{boundVariables: {color: {id: s + n}}, opacity: op}];
const cutPath = (w, h, [tl, tr, br, bl]) => `M${tl} 0L${w - tr} 0L${w} ${tr}L${w} ${h - br}L${w - br} ${h}L${bl} ${h}L0 ${h - bl}L0 ${tl}Z`;
// One painted shape: a cut polygon child (vector carrying fill and outline), or the frame itself.
const painted = (s, g, w, h, cuts, radius, fill, stroke, op) => {
  const f = paint(s, fill, op), st = paint(s, stroke);
  if (cuts) return {frame: {fills: [], cornerRadius: 0, strokes: []}, child: {type: "VECTOR", width: w, height: h, fills: f, strokes: st, strokeWeight: g.bw, strokeAlign: "INSIDE", vectorPaths: [{data: cutPath(w, h, cuts)}]}};
  return {frame: {fills: f, cornerRadius: radius, strokes: st, strokeWeight: g.bw, strokeAlign: "INSIDE"}, child: null};
};
const avatar = (s, on) => {
  const g = geom[s], d = 36;
  const tile = painted(s, g, d, d, g.tileCut, g.tileR, "color/primary", "color/primary", 0.2);
  const node = {name: "Status=" + (on ? "on" : "off"), type: "COMPONENT", width: d, height: d, clipsContent: false,
    children: [{type: "TEXT", characters: "AB", fontSize: d * 0.38, fills: paint(s, "color/primary")}]};
  Object.assign(node, tile.frame);
  if (tile.child) node.children.unshift(tile.child);
  if (on) {
    const sd = 11;
    const dot = painted(s, g, sd, sd, g.dotCut, g.dotR, "color/success", "color/surface", 1);
    node.children.push({name: "Status", type: "FRAME", width: sd, height: sd, x: d - sd + g.xs / 2, y: d - sd + g.xs / 2, ...dot.frame, children: dot.child ? [dot.child] : []});
  }
  return node;
};
const page = s => ({name: s + " / Feedback", children: [{name: "Avatar", type: "COMPONENT_SET", children: [avatar(s, false), avatar(s, true)]}]});
const figma = {variables: {getLocalVariableCollections: () => collections, getLocalVariables: () => vars}, root: {children: systems.map(page)}};
if (check(figma).length) process.exit(1);
const set = i => figma.root.children[i].children[0];
const off = i => set(i).children[0];
const on = i => set(i).children[1];
const dot = i => on(i).children.find(n => n.name === "Status");
off(4).cornerRadius = 18;
if (!check(figma).some(e => e.startsWith("Swiss"))) process.exit(2);
off(4).cornerRadius = 0;
off(1).children[0].fills = paint("Dodai", "color/text");
if (!check(figma).some(e => e.startsWith("Dodai"))) process.exit(3);
off(1).children[0].fills = paint("Dodai", "color/primary");
dot(1).strokes = paint("Dodai", "color/background");
if (!check(figma).some(e => e.startsWith("Dodai"))) process.exit(4);
dot(1).strokes = paint("Dodai", "color/surface");
off(0).children = off(0).children.filter(n => n.type !== "VECTOR");
if (!check(figma).some(e => e.startsWith("Cyberpunk"))) process.exit(5);
off(0).children.unshift({type: "VECTOR", width: 36, height: 36, fills: paint("Cyberpunk", "color/primary", 0.2), strokes: paint("Cyberpunk", "color/primary"), strokeWeight: 2, strokeAlign: "INSIDE", vectorPaths: [{data: "M0 0L36 0L36 0L36 24L24 36L0 36L0 36L0 0Z"}]});
off(3).strokeWeight = 1;
if (!check(figma).some(e => e.startsWith("Neobrutalism"))) process.exit(6);
off(3).strokeWeight = 2;
dot(2).x = 25;
if (!check(figma).some(e => e.startsWith("Material"))) process.exit(7);
dot(2).x = 36 - 11 + 2;
off(2).fills[0].opacity = 1;
if (!check(figma).some(e => e.startsWith("Material"))) process.exit(8);
off(2).fills[0].opacity = 0.2;
on(1).clipsContent = true;
if (!check(figma).some(e => e.startsWith("Dodai"))) process.exit(9);
on(1).clipsContent = false;
dot(4).cornerRadius = 5.5;
if (!check(figma).some(e => e.startsWith("Swiss"))) process.exit(10);
dot(4).cornerRadius = 0;
off(2).children[0].fontSize = 13;
if (!check(figma).some(e => e.startsWith("Material"))) process.exit(11);
off(2).children[0].fontSize = 36 * 0.38;
// Every mutation is undone: the restored mock must pass the checker again.
if (check(figma).length) process.exit(12);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: font checker rejects wrong family and absent face" [] {
    let js = '
const fs=require("fs"); const check=new Function("figma","FONT_SYSTEM",fs.readFileSync("scripts/design/check-fonts.js","utf8"));
const vars=["display","body","mono"].map((r)=>({name:"font/family/"+r,variableCollectionId:"c",valuesByMode:{base:r+", Fallback"}}));
const t=(f)=>({type:"TEXT",fontName:{family:f,style:"Regular"}});
const frame=(name,children)=>({type:"FRAME",name,children});
const page={name:"Material / Components",children:[frame("Heading / Text / Label",[t("display"),t("body"),t("body"),t("mono")]),frame("Mono / Muted",[t("mono"),t("body")]),frame("Kbd",[t("mono")]),frame("Tag",[0,1,2,3].map(()=>frame("tag",[t("body")]))) ]};
const figma={variables:{getLocalVariableCollections:()=>[{name:"material",id:"c",defaultModeId:"base"}],getLocalVariables:()=>vars},root:{children:[page]}};
if(check(figma,"material").length) process.exit(1);
page.children[0].children[3].fontName.family="body"; if(!check(figma,"material").length) process.exit(2);
page.children[0].children[3].fontName.family="mono"; vars.pop(); if(!check(figma,"material").length) process.exit(3);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: theme fonts require explicit output and known system" [] {
    let no_out = (do { ^nu scripts/design.nu build --font-system material } | complete)
    assert ($no_out.exit_code != 0)
    assert ($no_out.stderr | str contains 'requires an explicit --out')
    let default_alias = (do { ^nu scripts/design.nu build --font-system material --out ./dist/design/dodai.fig } | complete)
    assert ($default_alias.exit_code != 0)
    assert ($default_alias.stderr | str contains 'requires an explicit --out')
    let bad_system = (do { ^nu scripts/design.nu build --font-system ../invalid --out /tmp/ignored.fig } | complete)
    assert ($bad_system.exit_code != 0)
    assert ($bad_system.stderr | str contains 'unknown design system')
}

def "test design compare: reject a fig inside output before deleting it" [] {
    let root = (mktemp --directory)
    let script = ("scripts/compare-frames.nu" | path expand)
    let dir = $"($root)/dist/compare/material"
    mkdir $dir
    let fig = $"($dir)/input.fig"
    "keep" | save $fig
    let result = (do { cd $root; ^nu $script --design material --fig $fig } | complete)
    assert ($result.exit_code != 0)
    assert ($result.stderr | str contains 'design file must not be inside')
    assert equal (open --raw $fig) "keep"
    rm -rf $root
}

def main [] { run-tests }
