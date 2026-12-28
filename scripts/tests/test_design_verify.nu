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
const data = {"font/size/xxl":36, "font/size/xl":24, "font/size/sm":13, "font/size/xs":11, "font/label-case":"uppercase", "space/sm":8, "space/xs":4, "color/text":0, "color/text-muted":0, "color/info":0, "color/success":0, "color/warning":0, "color/danger":0, "color/on-info-solid":0, "color/on-success-solid":0, "color/on-warning-solid":0, "color/on-danger-solid":0, "shape/tag-corner-tl":"square", "shape/tag-corner-tr":"square", "shape/tag-corner-br":"square", "shape/tag-corner-bl":"square"};
const vars = collections.flatMap(c => Object.entries(data).map(([name,value]) => ({name, id:c.id+name, variableCollectionId:c.id, valuesByMode:{base:value}})));
const paint = (s,n) => [{boundVariables:{color:{id:s+n}}}];
const text = (s,characters,fontSize,color,upper=false) => ({type:"TEXT", characters, fontSize, textCase:upper?"UPPER":"ORIGINAL", lineHeight:{unit:"PERCENT",value:(1+Math.sqrt(5))*50}, fills:paint(s,color)});
const page = s => ({name:s+" / Components",children:[
  {type:"FRAME",name:"Heading / Text / Label",itemSpacing:0,children:[text(s,"Heading",24,"color/text",true),text(s,"Body text",13,"color/text"),text(s,"Label",13,"color/text",true),text(s,"Mono 0x2A",13,"color/text")]},
  {type:"FRAME",name:"Mono / Muted",itemSpacing:0,children:[text(s,"fn main()",13,"color/text"),text(s,"muted caption",13,"color/text-muted")]},
  {type:"FRAME",name:"Tag",children:["info","success","warning","danger"].map((tone,i)=>({type:"FRAME",paddingLeft:8,paddingRight:8,paddingTop:2,paddingBottom:2,fills:paint(s,"color/"+tone),children:[text(s,["Info","Done","Wait","Error"][i],11,"color/on-"+tone+"-solid",true)]}))}
]});
const figma = {variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(page)}};
if (check(figma).length) process.exit(1);
figma.root.children[0].children[1].children[1].fontSize=12;
if (!check(figma).some(e=>e.startsWith("Cyberpunk") && e.includes("text fixture"))) process.exit(2);
figma.root.children[0].children[1].children[1].fontSize=13;
const h=figma.root.children[0].children[0].children;
h[0].fontSize=36; if (!check(figma).some(e=>e.startsWith("Cyberpunk") && e.includes("text fixture"))) process.exit(6); h[0].fontSize=24;
h[1].textCase="UPPER"; if (!check(figma).some(e=>e.startsWith("Cyberpunk") && e.includes("text fixture"))) process.exit(7); h[1].textCase="ORIGINAL";
h[2].fills=paint("Cyberpunk","color/text-muted"); if (!check(figma).some(e=>e.startsWith("Cyberpunk") && e.includes("text fixture"))) process.exit(8); h[2].fills=paint("Cyberpunk","color/text");
h[2].textCase="ORIGINAL"; if (!check(figma).some(e=>e.startsWith("Cyberpunk") && e.includes("text fixture"))) process.exit(9); h[2].textCase="UPPER";
if (check(figma).length) process.exit(10);
const mode=vars.find(v=>v.id==="Cyberpunkfont/label-case"); mode.valuesByMode.base="normal";
h[0].textCase="ORIGINAL"; h[2].textCase="ORIGINAL";
const tagLabels=figma.root.children[0].children[2].children.map(t=>t.children[0]); tagLabels.forEach(t=>t.textCase="ORIGINAL");
if (check(figma).length) process.exit(11);
h[2].textCase="UPPER"; if (!check(figma).some(e=>e.startsWith("Cyberpunk") && e.includes("text fixture"))) process.exit(12);
mode.valuesByMode.base="uppercase"; h[0].textCase="UPPER"; tagLabels.forEach(t=>t.textCase="UPPER");
if (check(figma).length) process.exit(13);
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

def "test design build: switch geometry follows the tonal and non-tonal gpui switch" [] {
    let js = '
const fs = require("fs");
const check = new Function("figma", fs.readFileSync("scripts/design/check-switch.js", "utf8"));
const systems = ["Cyberpunk", "Dodai", "Material", "Neobrutalism", "Swiss"];
// Expected at rest, worked from gpui (choice.rs). Non-tonal: h = selection-box + 2, w = 1.9 h, thumb round(0.64 h),
// inset (h − d)/2 − 1, plus the border width where the track has a layout border (Rounded or Square; not Chamfered,
// which paints its outline: measured on the Cyberpunk switch). Tonal (Material): the M3 switch, 2 px OUTLINE. Shapes: Cyberpunk cuts the
// bottom-right corner of the track and thumb (min(16, size/3)); the others are pills at half the size, Swiss square.
const geom = {
  Cyberpunk: {tonal: false, w: 41.8, h: 22, outline: 2, d: {off: 14, on: 14}, x: {off: 3, on: 23.8}, y: {off: 3, on: 3}, chamfer: 16, bits: "0010", radius: 0, bw: 2, trackR: 0, thumbR: 0},
  Dodai: {tonal: false, w: 49.4, h: 26, outline: 1, d: {off: 17, on: 17}, x: {off: 4.5, on: 28.9}, y: {off: 4.5, on: 4.5}, chamfer: 0, bits: "0000", radius: 16, bw: 1, trackR: 13, thumbR: 8.5},
  Material: {tonal: true, w: 52, h: 32, outline: 2, d: {off: 16, on: 24}, x: {off: 8, on: 24}, y: {off: 8, on: 4}, chamfer: 0, bits: "0000", radius: 12, bw: 1, trackR: 16, thumbR: {off: 8, on: 12}},
  Neobrutalism: {tonal: false, w: 45.6, h: 24, outline: 2, d: {off: 15, on: 15}, x: {off: 5.5, on: 28.1}, y: {off: 5.5, on: 5.5}, chamfer: 0, bits: "0000", radius: 5, bw: 2, trackR: 12, thumbR: 7.5},
  Swiss: {tonal: false, w: 38, h: 20, outline: 1, d: {off: 13, on: 13}, x: {off: 3.5, on: 22.5}, y: {off: 3.5, on: 3.5}, chamfer: 0, bits: "0000", radius: 0, bw: 1, trackR: 0, thumbR: 0}
};
const color = (a) => ({r: 0, g: 0, b: 0, a});
const collections = systems.map(s => ({name: s, id: s, defaultModeId: "base"}));
const vars = systems.flatMap(s => {
  const g = geom[s];
  const nums = {"size/switch-track-w": g.tonal ? g.w : 0, "size/switch-track-h": g.tonal ? g.h : 0, "size/switch-handle-off": g.d.off, "size/switch-handle-on": g.d.on, "size/selection-box": g.tonal ? 0 : g.h - 2, "shape/border-width": g.bw, "shape/chamfer": g.chamfer, "shape/radius": g.radius};
  return [
    ...Object.entries(nums).map(([name, v]) => ({name, id: s + name, variableCollectionId: s, valuesByMode: {base: v}})),
    {name: "look/tonal", id: s + "look/tonal", variableCollectionId: s, valuesByMode: {base: g.tonal}},
    {name: "shape/chamfered-corners", id: s + "shape/chamfered-corners", variableCollectionId: s, valuesByMode: {base: g.bits}},
    ...["color/primary", "color/surface-container-highest", "color/outline", "color/on-primary"].map(name => ({name, id: s + name, variableCollectionId: s, valuesByMode: {base: color(1)}}))
  ];
});
const paint = (s, n) => [{boundVariables: {color: {id: s + n}}}];
const cutPath = (w, h, [tl, tr, br, bl]) => `M${tl} 0L${w - tr} 0L${w} ${tr}L${w} ${h - br}L${w - br} ${h}L${bl} ${h}L0 ${h - bl}L0 ${tl}Z`;
const painted = (s, name, w, h, fillName, strokeName, sw, cut, radius) => {
  const stroke = strokeName ? paint(s, strokeName) : [];
  if (cut) return {type: "FRAME", name, width: w, height: h, fills: [], cornerRadius: 0, strokes: [], children: [{type: "VECTOR", width: w, height: h, fills: paint(s, fillName), strokes: stroke, strokeWeight: sw, strokeAlign: "INSIDE", vectorPaths: [{data: cutPath(w, h, cut)}]}]};
  return {type: "FRAME", name, width: w, height: h, fills: paint(s, fillName), cornerRadius: radius, strokes: stroke, strokeWeight: sw, strokeAlign: "INSIDE", children: []};
};
const state = (s, on) => {
  const g = geom[s], st = on ? "on" : "off", d = g.d[st];
  const trackCut = g.chamfer > 0 ? [0, 0, Math.min(g.chamfer, Math.min(g.w, g.h) / 3), 0] : null;
  const thumbCut = g.chamfer > 0 ? [0, 0, Math.min(g.chamfer, d / 3), 0] : null;
  const track = painted(s, "Track", g.w, g.h, on ? "color/primary" : "color/surface-container-highest", "color/outline", g.outline, trackCut, g.trackR);
  const thumbR = typeof g.thumbR === "number" ? g.thumbR : g.thumbR[st];
  const handle = painted(s, "Handle", d, d, on ? "color/on-primary" : "color/outline", null, 0, thumbCut, thumbR);
  handle.x = g.x[st];
  handle.y = g.y[st];
  return {name: "State=" + st, type: "COMPONENT", children: [track, handle]};
};
const page = s => ({name: s + " / Controls", children: [{name: "Switch", type: "COMPONENT_SET", children: [state(s, false), state(s, true)]}]});
const figma = {variables: {getLocalVariableCollections: () => collections, getLocalVariables: () => vars}, root: {children: systems.map(page)}};
if (check(figma).length) process.exit(1);
const set = i => figma.root.children[i].children[0];
const st = (i, on) => set(i).children[on ? 1 : 0];
const track = (i, on) => st(i, on).children[0];
const handle = (i, on) => st(i, on).children[1];
track(1, false).strokeWeight = 2;
if (!check(figma).some(e => e.startsWith("Dodai"))) process.exit(2);
track(1, false).strokeWeight = 1;
track(2, false).width = 44;
if (!check(figma).some(e => e.startsWith("Material"))) process.exit(3);
track(2, false).width = 52;
track(2, false).strokeWeight = 1;
if (!check(figma).some(e => e.startsWith("Material"))) process.exit(4);
track(2, false).strokeWeight = 2;
handle(4, false).x = 2.5;
if (!check(figma).some(e => e.startsWith("Swiss"))) process.exit(5);
handle(4, false).x = 3.5;
const savedVector = track(0, false).children[0];
track(0, false).children = [];
if (!check(figma).some(e => e.startsWith("Cyberpunk"))) process.exit(6);
track(0, false).children = [savedVector];
handle(3, false).width = 16;
handle(3, false).height = 16;
if (!check(figma).some(e => e.startsWith("Neobrutalism"))) process.exit(7);
handle(3, false).width = 15;
handle(3, false).height = 15;
handle(1, true).cornerRadius = 9;
if (!check(figma).some(e => e.startsWith("Dodai"))) process.exit(8);
handle(1, true).cornerRadius = 8.5;
handle(0, true).x = 26.8;
if (!check(figma).some(e => e.startsWith("Cyberpunk"))) process.exit(9);
handle(0, true).x = 23.8;
handle(0, false).x = 5;
if (!check(figma).some(e => e.startsWith("Cyberpunk"))) process.exit(12);
handle(0, false).x = 3;
const cyberThumbVector = handle(0, false).children[0];
cyberThumbVector.strokes = paint("Cyberpunk", "color/outline");
if (!check(figma).some(e => e.startsWith("Cyberpunk"))) process.exit(11);
cyberThumbVector.strokes = [];
if (check(figma).length) process.exit(10);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: checkbox default and mixed geometry follows gpui" [] {
    let js = '
const fs = require("fs");
const check = new Function("figma", fs.readFileSync("scripts/design/check-checkbox.js", "utf8"));
const systems = ["Cyberpunk", "Dodai", "Material", "Neobrutalism", "Swiss"];
// Independently calculated from choice.rs and the exported default tokens.
const data = {
 Cyberpunk: {n:20, target:20, tonal:false, radius:0, chamfer:16, bits:"0010", bw:2, boxRadius:0, mark:14.4},
 Dodai: {n:24, target:24, tonal:false, radius:16, chamfer:0, bits:"0000", bw:1, boxRadius:6, mark:17.28},
 Material: {n:18, target:40, tonal:true, radius:12, chamfer:0, bits:"0000", bw:1, boxRadius:2, mark:14.04},
 Neobrutalism: {n:22, target:22, tonal:false, radius:5, chamfer:0, bits:"0000", bw:2, boxRadius:5, mark:15.84},
 Swiss: {n:18, target:18, tonal:false, radius:0, chamfer:0, bits:"0000", bw:1, boxRadius:0, mark:12.96}
};
const collections = systems.map(s => ({name:s, id:s, defaultModeId:"base"}));
const vars = systems.flatMap(s => {
 const d = data[s];
 const values = {"look/tonal":d.tonal,"size/selection-box":d.n,"shape/chamfer":d.chamfer,"shape/chamfered-corners":d.bits,"shape/radius":d.radius,"shape/border-width":d.bw,
   "shape/checkbox-corner-tl":"round:2","shape/checkbox-corner-tr":"round:2","shape/checkbox-corner-br":"round:2","shape/checkbox-corner-bl":"round:2",
   "color/primary":{},"color/surface":{},"color/on-surface-variant":{},"color/on-primary":{}};
 return Object.entries(values).map(([name,value]) => ({name, id:s+name, variableCollectionId:s, valuesByMode:{base:value}}));
});
const paint = (s, name, opacity=1) => [{opacity, boundVariables:{color:{id:s+name}}}];
const fixture = (s, state) => {
 const d=data[s], selected=state!=="off", cut=d.chamfer>0;
 const fill=paint(s, selected ? "color/primary" : "color/surface", d.tonal&&!selected ? 0 : 1);
 const stroke=d.tonal&&selected ? [] : paint(s, "color/on-surface-variant");
 const w=d.n, p=w/3;
 const box={type:"FRAME",name:"Checkbox box",width:w,height:w,x:(d.target-w)/2,y:(d.target-w)/2,cornerRadius:d.boxRadius, fills:cut?[]:fill,strokes:cut?[]:stroke,strokeWeight:d.tonal?2:d.bw,strokeAlign:"INSIDE",children:[]};
 if(cut) box.children.push({type:"VECTOR",width:w,height:w,fills:fill,strokes:stroke,strokeWeight:d.bw,strokeAlign:"INSIDE",vectorPaths:[{data:`M0 0L${w} 0L${w} 0L${w} ${w-p}L${w-p} ${w}L0 ${w}L0 ${w}L0 0Z`}]});
 const target={type:"FRAME",name:"Checkbox target",width:d.target,height:d.target,children:[box]};
 if(selected){const name=state==="mixed"?"Minus":"Check";target.children.push({type:"FRAME",name,width:d.mark,height:d.mark,x:(d.target-d.mark)/2,y:(d.target-d.mark)/2,children:[{name:name+" glyph",fills:paint(s,"color/on-primary"),children:[]}]});}
 return {name:"State="+state,type:"COMPONENT",children:[target]};
};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(s=>({name:s+" / Controls",children:[{name:"Checkbox",type:"COMPONENT_SET",children:["off","on","mixed"].map(st=>fixture(s,st))}]}))}};
if(check(figma).length) process.exit(1);
const set=i=>figma.root.children[i].children[0]; const target=(i,j)=>set(i).children[j].children[0]; const box=(i,j)=>target(i,j).children[0];
const fail=(i,code)=>{if(!check(figma).some(e=>e.startsWith(systems[i]))) process.exit(code);};
box(0,0).children[0].strokeWeight=1; fail(0,2); box(0,0).children[0].strokeWeight=2;
box(1,0).cornerRadius=12; fail(1,3); box(1,0).cornerRadius=6;
box(2,0).width=20; fail(2,4); box(2,0).width=18;
box(2,0).fills[0].opacity=1; fail(2,5); box(2,0).fills[0].opacity=0;
box(2,1).strokes=paint("Material","color/on-surface-variant"); fail(2,6); box(2,1).strokes=[];
target(3,2).children[1].name="Check"; fail(3,7); target(3,2).children[1].name="Minus";
target(4,1).children[1].width=14; fail(4,8); target(4,1).children[1].width=12.96;
const saved=box(0,1).children[0].vectorPaths[0].data; box(0,1).children[0].vectorPaths[0].data="M0 0L20 0Z"; fail(0,9); box(0,1).children[0].vectorPaths[0].data=saved;
const mixed=set(2).children.pop(); fail(2,10); set(2).children.push(mixed);
if(check(figma).length) process.exit(11);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: radio standard geometry and paint follow gpui" [] {
    let js = '
const fs=require("fs");
const check=new Function("figma",fs.readFileSync("scripts/design/check-radio.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Independent expected default-mode dimensions, radii and centred positions.
const data={
 Cyberpunk:{n:20,target:20,d:8,ringX:0,dotX:6,radius:0,chamfer:16,bits:"0010",bw:2,tonal:false},
 Dodai:{n:24,target:24,d:10,ringX:0,dotX:7,radius:16,chamfer:0,bits:"0000",bw:1,tonal:false},
 Material:{n:20,target:40,d:10,ringX:10,dotX:15,radius:12,chamfer:0,bits:"0000",bw:1,tonal:true},
 Neobrutalism:{n:22,target:22,d:9,ringX:0,dotX:6.5,radius:5,chamfer:0,bits:"0000",bw:2,tonal:false},
 Swiss:{n:18,target:18,d:7,ringX:0,dotX:5.5,radius:0,chamfer:0,bits:"0000",bw:1,tonal:false}
};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{
 const c=data[s], values={"look/tonal":c.tonal,"size/selection-box":c.n,"shape/chamfer":c.chamfer,"shape/chamfered-corners":c.bits,"shape/radius":c.radius,"shape/border-width":c.bw};
 return [...Object.entries(values).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}})),
 ...["color/on-surface","color/on-surface-variant","color/primary"].map(name=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:{a:1}}}))];
});
const paint=(s,n,opacity=1)=>[{opacity,boundVariables:{color:{id:s+n}}}];
const part=(s,name,side,pos,on)=>{
 const c=data[s], ring=name==="Ring", p={type:"FRAME",name,width:side,height:side,x:pos,y:pos,cornerRadius:c.radius>0?side/2:0,fills:[],strokes:[],children:[]};
 let shape=p;
 if(c.chamfer>0){const k=side/3;shape={type:"VECTOR",width:side,height:side,fills:[],strokes:[],vectorPaths:[{data:`M0 0L${side} 0L${side} 0L${side} ${side-k}L${side-k} ${side}L0 ${side}L0 ${side}L0 0Z`}]};p.children.push(shape);}
 shape.fills=paint(s,ring?"color/on-surface":"color/primary",ring&&c.tonal?0:1);
 if(ring){shape.strokes=paint(s,on?"color/primary":"color/on-surface-variant");shape.strokeWeight=c.tonal?2:c.bw;shape.strokeAlign="INSIDE";}
 return p;
};
const state=(s,on)=>{const c=data[s], target={type:"FRAME",name:"Radio target",width:c.target,height:c.target,children:[part(s,"Ring",c.n,c.ringX,on)]};if(on)target.children.push(part(s,"Dot",c.d,c.dotX,on));return {type:"COMPONENT",name:"State="+(on?"on":"off"),children:[target]};};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(s=>({name:s+" / Controls",children:[{name:"Radio",type:"COMPONENT_SET",children:[state(s,false),state(s,true)]}]}))}};
if(check(figma).length)process.exit(1);
const set=i=>figma.root.children[i].children[0], target=(i,j)=>set(i).children[j].children[0], ring=(i,j)=>target(i,j).children[0], dot=i=>target(i,1).children[1];
const fail=(i,code)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(code);};
const path=ring(0,0).children[0].vectorPaths[0].data;ring(0,0).children[0].vectorPaths[0].data="M0 0L20 0Z";fail(0,2);ring(0,0).children[0].vectorPaths[0].data=path;
dot(1).width=12;fail(1,3);dot(1).width=10;
ring(2,0).strokes=paint("Material","color/primary");fail(2,4);ring(2,0).strokes=paint("Material","color/on-surface-variant");
ring(2,1).fills[0].opacity=1;fail(2,5);ring(2,1).fills[0].opacity=0;
ring(2,1).strokeWeight=1;fail(2,6);ring(2,1).strokeWeight=2;
dot(3).x=6;fail(3,7);dot(3).x=6.5;
ring(4,0).cornerRadius=9;fail(4,8);ring(4,0).cornerRadius=0;
const saved=target(0,1).children.pop();fail(0,9);target(0,1).children.push(saved);
const missing=set(2).children.pop();fail(2,10);set(2).children.push(missing);
dot(2).fills=paint("Material","color/on-surface");fail(2,11);dot(2).fills=paint("Material","color/primary");
if(check(figma).length)process.exit(12);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: font checker rejects wrong family and absent face" [] {
    let js = '
const fs=require("fs"); const check=new Function("figma","FONT_SYSTEM",fs.readFileSync("scripts/design/check-fonts.js","utf8"));
const families={display:"Roboto",body:"Roboto",mono:"Roboto Mono"};
const vars=Object.keys(families).map((r)=>({name:"font/family/"+r,variableCollectionId:"c",valuesByMode:{base:families[r]+", Fallback"}}));
const t=(f)=>({type:"TEXT",fontName:{family:families[f],style:"Regular"}});
const frame=(name,children)=>({type:"FRAME",name,children});
const placeholder={...t("body"),name:"Placeholder"};
const page={name:"Material / Components",children:[frame("Heading / Text / Label",[t("display"),t("body"),t("body"),t("mono")]),frame("Mono / Muted",[t("mono"),t("body")]),frame("Kbd",[t("mono")]),frame("Tag",[0,1,2,3].map(()=>frame("tag",[t("body")]))),frame("TextInput",[placeholder])]};
const buttonLabel=t("body");
const variant={type:"COMPONENT",name:"Variant=primary, State=idle",children:[buttonLabel]};
const set={type:"COMPONENT_SET",name:"Button",children:[variant]};
const buttonPage={name:"Material / Button",children:[set]};
const figma={variables:{getLocalVariableCollections:()=>[{name:"material",id:"c",defaultModeId:"base"}],getLocalVariables:()=>vars},root:{children:[page,buttonPage]}};
const pass=()=>{if(check(figma,"material").length) process.exit(1)};
const fail=()=>{if(!check(figma,"material").length) process.exit(2)};
pass();
page.children[0].children[3].fontName.family="Roboto"; fail(); page.children[0].children[3].fontName.family="Roboto Mono";
const mono=vars.pop(); fail(); vars.push(mono);
placeholder.fontName.family="Inter"; fail(); placeholder.fontName.family="Roboto";
placeholder.fontName.style="Bold"; fail(); placeholder.fontName.style="Regular";
buttonLabel.fontName.family="Inter"; fail(); buttonLabel.fontName.family="Roboto";
buttonPage.children.pop(); fail(); buttonPage.children.push(set);
set.children.push(variant); fail(); set.children.pop();
page.children.push(page.children[4]); fail(); page.children.pop();
pass();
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

def "test design build: slider example geometry follows the gpui rail" [] {
    let js = '
const fs = require("fs");
const check = new Function("figma", fs.readFileSync("scripts/design/check-slider.js", "utf8"));
const systems = ["Cyberpunk", "Dodai", "Material", "Neobrutalism", "Swiss"];
// Independent expected geometry for the two values (0.25, 0.6875).
const configs = {
  Cyberpunk: {thumb:16, th:6, bw:2, tonal:false, radius:0, chamfer:16, bits:"0010", segments:10, xs:[36,99]},
  Dodai: {thumb:22, th:6, bw:1, tonal:false, radius:16, chamfer:0, bits:"0000", segments:0, xs:[34.5,94.875]},
  Material: {thumb:20, th:4, bw:1, tonal:true, radius:12, chamfer:0, bits:"0000", segments:0, xs:[35,96.25]},
  Neobrutalism: {thumb:20, th:6, bw:2, tonal:false, radius:5, chamfer:0, bits:"0000", segments:0, xs:[35,96.25]},
  Swiss: {thumb:14, th:6, bw:1, tonal:false, radius:0, chamfer:0, bits:"0000", segments:0, xs:[36.5,100.375]}
};
const collections = systems.map(s => ({name:s, id:s, defaultModeId:"base"}));
const vars = systems.flatMap(s => {
  const c=configs[s], values={"look/tonal":c.tonal,"size/slider-thumb":c.thumb,"shape/border-width":c.bw,"shape/radius":c.radius,"shape/chamfer":c.chamfer,"shape/chamfered-corners":c.bits,"look/progress-segments":c.segments};
  return [...Object.entries(values).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}})),
    ...["kit/progress-track","kit/progress-fill","kit/progress-border","color/primary"].map(name=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:{a:1}}}))];
});
const paint = (s,n) => [{boundVariables:{color:{id:s+n}}}];
const part = (s,name,w,h,fill,edge) => {
  const c=configs[s], p={type:"FRAME",name,width:w,height:h,fills:[],strokes:[],cornerRadius:0,children:[]};
  let shape=p;
  if (c.chamfer > 0) {
    const k=Math.min(c.chamfer,Math.min(w,h)/3);
    shape={type:"VECTOR",width:w,height:h,vectorPaths:[{data:`M0 0L${w} 0L${w} 0L${w} ${h-k}L${w-k} ${h}L0 ${h}L0 ${h}L0 0Z`}],fills:[],strokes:[]};
    p.children.push(shape);
  } else p.cornerRadius=c.radius>0?h/2:0;
  shape.fills=paint(s,fill);
  if (edge) { shape.strokes=paint(s,edge); shape.strokeWeight=c.bw; shape.strokeAlign="INSIDE"; }
  return p;
};
const state = (s,on) => {
  const c=configs[s], fraction=on?110/160:0.25, y=(c.thumb+4-c.th)/2;
  const track=part(s,"Track",160,c.th,"kit/progress-track","kit/progress-border");
  const fill=part(s,"Fill",on?110:40,c.th,"kit/progress-fill",null);
  track.x=fill.x=0; track.y=y; fill.y=y;
  const gaps=Array.from({length:Math.max(0,c.segments-1)},(_,i)=>({type:"RECTANGLE",name:`Segment ${i+1}`,width:3,height:c.th,x:160*(i+1)/c.segments,y,fills:paint(s,"kit/progress-track")}));
  const knob=part(s,"Thumb",c.thumb,c.thumb,"color/primary",null);
  knob.x=c.xs[on?1:0]; knob.y=2;
  return {type:"COMPONENT",name:on?"State=on":"State=off",width:160,height:c.thumb+4,children:[track,fill,...gaps,knob]};
};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(s=>({name:s+" / Controls",children:[{type:"COMPONENT_SET",name:"Slider",children:[state(s,false),state(s,true)]}]}))}};
const slider=i=>figma.root.children[i].children[0].children;
const node=(i,on,n)=>slider(i)[on?1:0].children.find(x=>x.name===n);
if(check(figma).length) process.exit(1);
node(2,false,"Track").height=6; if(!check(figma).some(e=>e.startsWith("Material"))) process.exit(2); node(2,false,"Track").height=4;
node(0,true,"Thumb").x=102; if(!check(figma).some(e=>e.startsWith("Cyberpunk"))) process.exit(3); node(0,true,"Thumb").x=99;
node(4,false,"Thumb").cornerRadius=7; if(!check(figma).some(e=>e.startsWith("Swiss"))) process.exit(4); node(4,false,"Thumb").cornerRadius=0;
node(0,false,"Track").children[0].strokes=[]; if(!check(figma).some(e=>e.startsWith("Cyberpunk"))) process.exit(5); node(0,false,"Track").children[0].strokes=paint("Cyberpunk","kit/progress-border");
node(1,false,"Fill").fills=paint("Dodai","color/primary"); if(!check(figma).some(e=>e.startsWith("Dodai"))) process.exit(6); node(1,false,"Fill").fills=paint("Dodai","kit/progress-fill");
node(0,false,"Segment 1").x=17; if(!check(figma).some(e=>e.startsWith("Cyberpunk"))) process.exit(7); node(0,false,"Segment 1").x=16;
node(3,true,"Track").strokeWeight=1; if(!check(figma).some(e=>e.startsWith("Neobrutalism"))) process.exit(8); node(3,true,"Track").strokeWeight=2;
node(2,false,"Thumb").y=0; if(!check(figma).some(e=>e.startsWith("Material"))) process.exit(9); node(2,false,"Thumb").y=2;
const children=slider(0)[0].children; [children[0],children[1]]=[children[1],children[0]];
if(!check(figma).some(e=>e.startsWith("Cyberpunk"))) process.exit(11); [children[0],children[1]]=[children[1],children[0]];
node(4,false,"Fill").x=1; if(!check(figma).some(e=>e.startsWith("Swiss"))) process.exit(12); node(4,false,"Fill").x=0;
if(check(figma).length) process.exit(10);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: progress example bars follow gpui" [] {
    let js = '
const fs = require("fs");
const check = new Function("figma", fs.readFileSync("scripts/design/check-progress.js", "utf8"));
const systems = ["Cyberpunk", "Dodai", "Material", "Neobrutalism", "Swiss"];
// Independent expected dimensions and shapes for 50 and 120px active parts.
const configs = {
  Cyberpunk: {h:6, bw:2, tonal:false, radius:0, chamfer:16, bits:"0010", segments:10},
  Dodai: {h:6, bw:1, tonal:false, radius:16, chamfer:0, bits:"0000", segments:0},
  Material: {h:4, bw:1, tonal:true, radius:12, chamfer:0, bits:"0000", segments:0},
  Neobrutalism: {h:6, bw:2, tonal:false, radius:5, chamfer:0, bits:"0000", segments:0},
  Swiss: {h:6, bw:1, tonal:false, radius:0, chamfer:0, bits:"0000", segments:0}
};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{
  const c=configs[s], values={"look/tonal":c.tonal,"size/bar-thickness":6,"shape/border-width":c.bw,"shape/radius":c.radius,"shape/chamfer":c.chamfer,"shape/chamfered-corners":c.bits,"look/progress-segments":c.segments};
  return [...Object.entries(values).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}})),
    ...["kit/progress-track","kit/progress-fill","kit/progress-border","color/primary"].map(name=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:{a:1}}}))];
});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const part=(s,name,w,ink,edge)=>{
  const c=configs[s], h=c.h, node={type:"FRAME",name,x:0,y:0,width:w,height:h,fills:[],strokes:[],cornerRadius:0,children:[]};
  let shape=node;
  if(c.chamfer>0) {
    shape={type:"VECTOR",width:w,height:h,vectorPaths:[{data:`M0 0L${w} 0L${w} 0L${w} 4L${w-2} 6L0 6L0 6L0 0Z`}],fills:[],strokes:[]};
    node.children.push(shape);
  } else node.cornerRadius=c.radius>0?3:0;
  shape.fills=paint(s,ink);
  if(edge) {shape.strokes=paint(s,edge);shape.strokeWeight=c.bw;shape.strokeAlign="INSIDE";}
  return node;
};
const state=(s,on)=>{
  const c=configs[s], w=on?120:50;
  let children;
  if(c.tonal) {
    children=[{type:"RECTANGLE",name:"Fill",x:0,y:0,width:w,height:4,cornerRadius:2,fills:paint(s,"kit/progress-fill"),strokes:[]},
      {type:"RECTANGLE",name:"Track",x:on?124:54,y:0,width:on?36:106,height:4,cornerRadius:2,fills:paint(s,"kit/progress-track"),strokes:[]},
      {type:"ELLIPSE",name:"Stop",x:156,y:0,width:4,height:4,fills:paint(s,"kit/progress-fill"),strokes:[]}];
  } else {
    children=[part(s,"Track",160,"kit/progress-track","kit/progress-border"),part(s,"Fill",w,"kit/progress-fill",null),
      ...Array.from({length:Math.max(0,c.segments-1)},(_,i)=>({type:"RECTANGLE",name:`Segment ${i+1}`,x:16*(i+1),y:0,width:3,height:6,fills:paint(s,"kit/progress-track"),strokes:[]}))];
  }
  return {type:"COMPONENT",name:on?"State=on":"State=off",width:160,height:c.h,children};
};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(s=>({name:s+" / Controls",children:[{type:"COMPONENT_SET",name:"Progress",children:[state(s,false),state(s,true)]}]}))}};
const bar=(i,on)=>figma.root.children[i].children[0].children[on?1:0].children;
const node=(i,on,n)=>bar(i,on).find(x=>x.name===n);
if(check(figma).length) process.exit(1);
node(2,false,"Track").x=50; if(!check(figma).some(e=>e.startsWith("Material"))) process.exit(2); node(2,false,"Track").x=54;
node(2,true,"Stop").x=154; if(!check(figma).some(e=>e.startsWith("Material"))) process.exit(3); node(2,true,"Stop").x=156;
node(0,false,"Segment 2").x=33; if(!check(figma).some(e=>e.startsWith("Cyberpunk"))) process.exit(4); node(0,false,"Segment 2").x=32;
node(0,true,"Track").children[0].strokes=[]; if(!check(figma).some(e=>e.startsWith("Cyberpunk"))) process.exit(5); node(0,true,"Track").children[0].strokes=paint("Cyberpunk","kit/progress-border");
node(1,false,"Fill").fills=paint("Dodai","color/primary"); if(!check(figma).some(e=>e.startsWith("Dodai"))) process.exit(6); node(1,false,"Fill").fills=paint("Dodai","kit/progress-fill");
node(4,false,"Track").cornerRadius=3; if(!check(figma).some(e=>e.startsWith("Swiss"))) process.exit(7); node(4,false,"Track").cornerRadius=0;
node(3,true,"Track").strokeWeight=1; if(!check(figma).some(e=>e.startsWith("Neobrutalism"))) process.exit(8); node(3,true,"Track").strokeWeight=2;
node(2,false,"Fill").height=6; if(!check(figma).some(e=>e.startsWith("Material"))) process.exit(9); node(2,false,"Fill").height=4;
const c=bar(0,false); [c[0],c[1]]=[c[1],c[0]]; if(!check(figma).some(e=>e.startsWith("Cyberpunk"))) process.exit(10); [c[0],c[1]]=[c[1],c[0]];
node(1,true,"Fill").width=119; if(!check(figma).some(e=>e.startsWith("Dodai"))) process.exit(11); node(1,true,"Fill").width=120;
const path=node(0,false,"Fill").children[0].vectorPaths[0]; const original=path.data; path.data=original.replace("L48 6", "L47 6"); if(!check(figma).some(e=>e.startsWith("Cyberpunk"))) process.exit(13); path.data=original;
if(check(figma).length) process.exit(12);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: tab resolved ink and tonal indicator" [] {
    let js = '
const fs = require("fs");
const check = new Function("figma", fs.readFileSync("scripts/design/check-tab.js", "utf8"));
const systems = ["Cyberpunk", "Dodai", "Material", "Neobrutalism", "Swiss"];
// Default mode expectations are independent of the checker formulas.
const data = {
 Cyberpunk:{ctrl:48,h:48,pad:16,size:15,upper:true,tonal:false,seg:false,bw:2,bg:true,ind:true,outline:false},
 Dodai:{ctrl:48,h:42,pad:16,size:15,upper:false,tonal:false,seg:true,bw:1,bg:true,ind:false,outline:false},
 Material:{ctrl:40,h:40,pad:16,size:14,upper:false,tonal:true,seg:false,bw:1,bg:false,ind:true,outline:false},
 Neobrutalism:{ctrl:40,h:40,pad:16,size:16,upper:false,tonal:false,seg:false,bw:2,bg:true,ind:true,outline:true},
 Swiss:{ctrl:40,h:40,pad:16,size:15,upper:true,tonal:false,seg:false,bw:1,bg:false,ind:true,outline:false}
};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const c=data[s], values={"look/tonal":c.tonal,"look/segmented-tabs":c.seg,"shape/control-height":c.ctrl,"shape/border-width":c.bw,"space/md":c.pad,"font/size/md":c.size,"font/label-case":c.upper?"uppercase":"none","tab/selected-has-bg":c.bg,"tab/selected-has-indicator":c.ind,"tab/selected-outline":c.outline};return [...Object.entries(values).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}})), ...["tab/idle-fg","tab/selected-fg","tab/selected-bg","tab/selected-indicator"].map(name=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:{a:1}}}))];});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const state=(s,on)=>{const c=data[s],label={type:"TEXT",name:"Label",characters:"Tab",fontSize:c.size,textCase:c.upper?"UPPER":"ORIGINAL",fills:paint(s,on?"tab/selected-fg":"tab/idle-fg"),lineHeight:c.tonal?{unit:"PIXELS",value:20}:{unit:"AUTO"}};
 const children=[label];if(c.tonal&&on)children.push({type:"RECTANGLE",name:"Indicator",layoutPositioning:"ABSOLUTE",width:120,height:3,x:0,y:37,topLeftRadius:3,topRightRadius:3,bottomLeftRadius:0,bottomRightRadius:0,fills:paint(s,"tab/selected-indicator")});
 return {type:"COMPONENT",name:"State="+(on?"on":"off"),width:120,height:c.h,layoutMode:"HORIZONTAL",counterAxisAlignItems:"CENTER",paddingLeft:c.pad,paddingRight:c.pad,paddingTop:0,paddingBottom:0,children};};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(s=>({name:s+" / Controls",children:[{name:"Tab",type:"COMPONENT_SET",children:[state(s,false),state(s,true)]}]}))}};
const set=i=>figma.root.children[i].children[0], st=(i,j)=>set(i).children[j], label=(i,j)=>st(i,j).children[0], indicator=()=>st(2,1).children[1];
const fail=(i,code)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(code);};
if(check(figma).length)process.exit(1);
st(0,0).height=48.5;fail(0,2);st(0,0).height=48;
st(1,1).height=48;fail(1,3);st(1,1).height=42;
st(4,0).paddingLeft=12;fail(4,4);st(4,0).paddingLeft=16;
label(0,0).textCase="ORIGINAL";fail(0,5);label(0,0).textCase="UPPER";
label(3,1).fontSize=15;fail(3,6);label(3,1).fontSize=16;
label(2,0).fills=paint("Material","tab/selected-fg");fail(2,7);label(2,0).fills=paint("Material","tab/idle-fg");
indicator().height=2;fail(2,8);indicator().height=3;
indicator().topLeftRadius=0;fail(2,9);indicator().topLeftRadius=3;
indicator().fills=paint("Material","tab/idle-fg");fail(2,10);indicator().fills=paint("Material","tab/selected-indicator");
const missing=st(2,1).children.pop();fail(2,11);st(2,1).children.push(missing);
const absent=set(0).children.pop();fail(0,12);set(0).children.push(absent);
// Some(transparent) is still present: it changes the chosen marker, irrespective of alpha.
const v=(s,n)=>vars.find(x=>x.variableCollectionId===s&&x.name===n);
v("Material","tab/selected-bg").valuesByMode.base={r:0,g:0,b:0,a:0};
v("Material","tab/selected-has-bg").valuesByMode.base=true;fail(2,14);v("Material","tab/selected-has-bg").valuesByMode.base=false;
v("Material","tab/selected-has-indicator").valuesByMode.base=false;fail(2,15);v("Material","tab/selected-has-indicator").valuesByMode.base=true;
v("Material","tab/selected-outline").valuesByMode.base=true;fail(2,16);v("Material","tab/selected-outline").valuesByMode.base=false;
v("Swiss","tab/selected-outline").valuesByMode.base="false";fail(4,17);v("Swiss","tab/selected-outline").valuesByMode.base=false;
label(3,1).fills=paint("Neobrutalism","tab/idle-fg");fail(3,18);label(3,1).fills=paint("Neobrutalism","tab/selected-fg");
if(check(figma).length)process.exit(13);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: input geometry and rest paint follow gpui" [] {
    let js = '
const fs=require("fs");
const check=new Function("figma",fs.readFileSync("scripts/design/check-input.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Default mode expectations: heights, font sizes, padding, stroke, role corners, text x.
const data={
 Cyberpunk:{h:48,size:15,lh:22,pad:8,bw:2,corners:["square","square","cut:16","square"],radius:0,x:8},
 Dodai:{h:48,size:15,lh:22,pad:12,bw:1,corners:["round:16","round:16","round:16","round:16"],radius:16,x:13},
 Material:{h:40,size:14,lh:20,pad:8,bw:1,corners:["round:4","round:4","square","square"],radius:4,x:9},
 Neobrutalism:{h:40,size:16,lh:23,pad:8,bw:2,corners:["round:5","round:5","round:5","round:5"],radius:5,x:10},
 Swiss:{h:40,size:15,lh:22,pad:8,bw:1,corners:["square","square","square","square"],radius:0,x:9}
};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const c=data[s];const vals={"shape/control-height":c.h,"shape/border-width":c.bw,"space/sm":c.pad,"font/size/md":c.size};["tl","tr","br","bl"].forEach((q,i)=>vals["shape/input-corner-"+q]=c.corners[i]);return [...Object.entries(vals).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}})), ...["kit/select-bg","kit/select-border","kit/select-fg"].map(name=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:{a:1}}}))];});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const state=(s,on)=>{const c=data[s], label={type:"TEXT",characters:on?"Typing":"Placeholder",fontSize:c.size,lineHeight:{unit:"PIXELS",value:c.lh},height:c.lh,x:c.x,y:(c.h-c.lh)/2,fills:paint(s,on?"kit/select-fg":"placeholder")}; const field={type:"COMPONENT",name:"State="+(on?"on":"off"),width:200,height:c.h,cornerRadius:c.radius,fills:paint(s,"kit/select-bg"),strokes:paint(s,on?"focused":"kit/select-border"),strokeWeight:c.bw,strokeAlign:"INSIDE",children:[label]}; if(s==="Cyberpunk"){field.fills=[];field.strokes=[];field.children.unshift({type:"VECTOR",width:200,height:48,fills:paint(s,"kit/select-bg"),strokes:paint(s,on?"focused":"kit/select-border"),strokeWeight:2,strokeAlign:"INSIDE",vectorPaths:[{data:"M0 0L200 0L200 0L200 32L184 48L0 48L0 48L0 0Z"}]});}return field;};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(s=>({name:s+" / Controls",children:[{name:"Input",type:"COMPONENT_SET",children:[state(s,false),state(s,true)]}]}))}};
if(check(figma).length)process.exit(1);
const field=(i,j)=>figma.root.children[i].children[0].children[j];const label=(i,j)=>field(i,j).children.find(x=>x.type==="TEXT");const fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
const vector=field(0,0).children[0];const path=vector.vectorPaths[0].data;vector.vectorPaths[0].data="M0 0L200 0Z";fail(0,2);vector.vectorPaths[0].data=path;
label(0,0).x=10;fail(0,3);label(0,0).x=8;
field(1,1).cornerRadius=24;fail(1,4);field(1,1).cornerRadius=16;
field(2,0).strokes=paint("Material","kit/select-bg");fail(2,5);field(2,0).strokes=paint("Material","kit/select-border");
label(2,1).lineHeight.value=22;fail(2,6);label(2,1).lineHeight.value=20;
field(3,1).strokeWeight=1;fail(3,7);field(3,1).strokeWeight=2;
label(4,0).fontSize=14;fail(4,8);label(4,0).fontSize=15;
label(1,1).fills=paint("Dodai","kit/select-bg");fail(1,9);label(1,1).fills=paint("Dodai","kit/select-fg");
field(4,0).fills=paint("Swiss","kit/select-border");fail(4,10);field(4,0).fills=paint("Swiss","kit/select-bg");
const missing=figma.root.children[2].children[0].children.pop();fail(2,11);figma.root.children[2].children[0].children.push(missing);
if(check(figma).length)process.exit(12);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: snackbar geometry and paint follow gpui" [] {
    let js = '
const fs=require("fs");
const check=new Function("figma",fs.readFileSync("scripts/design/check-snackbar.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Default-mode values: role corners, spacing, size, secondary outline and Snackbar outline.
const data={
 Cyberpunk:{sm:8,lg:24,size:15,bw:2,corners:["square","square","cut:16","square"],radius:0,border:1,secondary:0},
 Dodai:{sm:12,lg:24,size:15,bw:1,corners:["round:20","round:20","round:20","round:20"],radius:20,border:0,secondary:1},
 Material:{sm:8,lg:24,size:14,bw:1,corners:["round:4","round:4","round:4","round:4"],radius:4,border:0,secondary:0},
 Neobrutalism:{sm:8,lg:24,size:16,bw:2,corners:["round:5","round:5","round:5","round:5"],radius:5,border:1,secondary:1},
 Swiss:{sm:8,lg:24,size:15,bw:1,corners:["square","square","square","square"],radius:0,border:1,secondary:1}
};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const c=data[s], vals={"shape/border-width":c.bw,"space/lg":c.lg,"space/sm":c.sm,"font/size/md":c.size,"kit/snackbar-border":{a:c.border},"button/secondary-idle-border":{a:c.secondary},"kit/snackbar-bg":{a:1},"kit/snackbar-fg":{a:1}};["tl","tr","br","bl"].forEach((q,i)=>vals["shape/snackbar-corner-"+q]=c.corners[i]);return Object.entries(vals).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}));});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const make=s=>{const c=data[s],cut=s==="Cyberpunk",stroke=c.border&&c.secondary,inset=stroke&&!cut?c.bw:0,w=226+2*(c.sm-8)+2*inset,h=40+2*(c.sm-8)+2*inset;const txt=(str,colour)=>({type:"TEXT",characters:str,fontSize:c.size,lineHeight:{unit:"PERCENT",value:(1+Math.sqrt(5))*50},fills:paint(s,colour)});const label=txt("Message sent","kit/snackbar-fg"),action={type:"FRAME",name:"Action",layoutMode:"HORIZONTAL",layoutSizingHorizontal:"HUG",layoutSizingVertical:"HUG",paddingLeft:c.sm,paddingRight:c.sm,fills:[],children:[txt("UNDO","placeholder")]};const bar={name:"Snackbar",type:"COMPONENT",width:w,height:h,layoutMode:"HORIZONTAL",layoutSizingHorizontal:"HUG",layoutSizingVertical:"HUG",counterAxisAlignItems:"CENTER",primaryAxisAlignItems:"MIN",paddingLeft:c.lg+inset,paddingRight:c.lg+inset,paddingTop:c.sm+inset,paddingBottom:c.sm+inset,itemSpacing:c.lg,cornerRadius:c.radius,fills:paint(s,"kit/snackbar-bg"),strokes:stroke?paint(s,"kit/snackbar-border"):[],strokeWeight:c.bw,strokeAlign:"INSIDE",children:[label,action]};label.width=90;label.height=24;label.x=c.lg+inset;action.width=48+2*c.sm;action.height=24;action.x=label.x+label.width+c.lg;action.children[0].width=48;action.children[0].x=c.sm;if(cut){bar.fills=[];bar.children.unshift({type:"VECTOR",width:226,height:40,vectorPaths:[{data:"M0 0L226 0L226 0L226 26.6666666667L212.6666666667 40L0 40L0 40L0 0Z"}],fills:paint(s,"kit/snackbar-bg"),strokes:[]});}return bar;};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(s=>({name:s+" / Feedback",children:[make(s)]}))}};
if(check(figma).length)process.exit(1);
const bar=i=>figma.root.children[i].children[0],label=i=>bar(i).children.find(x=>x.type==="TEXT"),action=i=>bar(i).children.find(x=>x.name==="Action"),fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
const vec=bar(0).children[0],path=vec.vectorPaths[0].data;vec.vectorPaths[0].data="M0 0L226 0Z";fail(0,2);vec.vectorPaths[0].data=path;
bar(1).paddingLeft=16;fail(1,3);bar(1).paddingLeft=24;
bar(2).cornerRadius=2;fail(2,4);bar(2).cornerRadius=4;
bar(3).strokeWeight=1;fail(3,5);bar(3).strokeWeight=2;
bar(4).strokes=paint("Swiss","kit/snackbar-bg");fail(4,6);bar(4).strokes=paint("Swiss","kit/snackbar-border");
label(2).fills=paint("Material","kit/snackbar-bg");fail(2,7);label(2).fills=paint("Material","kit/snackbar-fg");
action(0).paddingRight=0;fail(0,8);action(0).paddingRight=8;
bar(1).layoutSizingVertical="FIXED";fail(1,9);bar(1).layoutSizingVertical="HUG";
label(4).fontSize=14;fail(4,10);label(4).fontSize=15;
bar(3).itemSpacing=16;fail(3,11);bar(3).itemSpacing=24;
action(0).x=label(0).x+label(0).width;fail(0,12);action(0).x=label(0).x+label(0).width+24;
if(check(figma).length)process.exit(13);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: card geometry and card paint follow gpui" [] {
    let js = '
const fs=require("fs");
const check=new Function("figma",fs.readFileSync("scripts/design/check-card.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Default mode geometry and whether an outline exists in any mode.
const data={Cyberpunk:{r:0,ch:16,bits:"0010",bw:2,gap:8,lg:18,sm:13,uc:true,edge:[1,0,1]},Dodai:{r:16,ch:0,bits:"0000",bw:1,gap:12,lg:18,sm:13,uc:false,edge:[0,0,1]},Material:{r:12,ch:0,bits:"0000",bw:1,gap:8,lg:18,sm:13,uc:false,edge:[0,0,1]},Neobrutalism:{r:5,ch:0,bits:"0000",bw:2,gap:8,lg:20,sm:14,uc:false,edge:[1,1,1]},Swiss:{r:0,ch:0,bits:"0000",bw:1,gap:8,lg:19,sm:13,uc:true,edge:[1,1,1]}};
const variants=["Elevated","Filled","Outlined"];
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const d=data[s];const vals={"shape/radius":d.r,"shape/chamfer":d.ch,"shape/chamfered-corners":d.bits,"shape/border-width":d.bw,"space/sm":d.gap,"space/lg":24,"font/size/lg":d.lg,"font/size/sm":d.sm,"font/label-case":d.uc?"uppercase":"none"};const numeric=Object.entries(vals).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}));const colors=["color/text-muted",...variants.flatMap(v=>["kit/card-"+v.toLowerCase()+"-bg","kit/card-"+v.toLowerCase()+"-border"])].map(name=>{const i=variants.findIndex(v=>name==="kit/card-"+v.toLowerCase()+"-border");return {name,id:s+name,variableCollectionId:s,valuesByMode:{base:{a:i<0?1:0},other:{a:i<0?1:d.edge[i]}}}});return [...numeric,...colors];});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const card=(s,v,i)=>{const d=data[s],key="kit/card-"+v.toLowerCase(),label=(text,size,ink,uc)=>({type:"TEXT",characters:text,fontSize:size,lineHeight:{unit:"PERCENT",value:161.80339887498948},textCase:uc?"UPPER":"ORIGINAL",fills:paint(s,ink)});const c={type:"COMPONENT",name:"Variant="+v,width:160,height:112,layoutMode:"VERTICAL",layoutSizingVertical:"HUG",layoutSizingHorizontal:"FIXED",itemSpacing:d.gap,paddingLeft:24,paddingRight:24,paddingTop:24,paddingBottom:24,cornerRadius:d.r,fills:paint(s,key+"-bg"),strokes:d.edge[i]?paint(s,key+"-border"):[],strokeWeight:d.bw,strokeAlign:"INSIDE",children:[label("Title",d.lg,"headline",d.uc),label("Supporting text",d.sm,"color/text-muted",false)]};if(d.ch){c.fills=[];c.strokes=[];c.children.unshift({type:"VECTOR",width:160,height:112,fills:paint(s,key+"-bg"),strokes:d.edge[i]?paint(s,key+"-border"):[],strokeWeight:d.bw,strokeAlign:"INSIDE",vectorPaths:[{data:"M0 0L160 0L160 0L160 96L144 112L0 112L0 112L0 0Z"}]});}return c;};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(s=>({name:s+" / Feedback",children:[{name:"Card",type:"COMPONENT_SET",children:variants.map((v,i)=>card(s,v,i))}]}))}};
const get=(i,j)=>figma.root.children[i].children[0].children[j];const fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
if(check(figma).length)process.exit(1);
const vector=get(0,0).children[0],path=vector.vectorPaths[0].data;vector.vectorPaths[0].data="M0 0L160 0Z";fail(0,2);vector.vectorPaths[0].data=path;
get(1,1).cornerRadius=48;fail(1,3);get(1,1).cornerRadius=16;
get(2,0).fills=paint("Material","kit/card-filled-bg");fail(2,4);get(2,0).fills=paint("Material","kit/card-elevated-bg");
get(3,1).strokeWeight=1;fail(3,5);get(3,1).strokeWeight=2;
get(4,2).paddingLeft=16;fail(4,6);get(4,2).paddingLeft=24;
get(0,2).itemSpacing=4;fail(0,7);get(0,2).itemSpacing=8;
get(2,1).layoutSizingVertical="FIXED";fail(2,8);get(2,1).layoutSizingVertical="HUG";
get(3,0).children[1].fills=paint("Neobrutalism","kit/card-filled-bg");fail(3,9);get(3,0).children[1].fills=paint("Neobrutalism","color/text-muted");
get(4,0).children[0].fontSize=15;fail(4,10);get(4,0).children[0].fontSize=19;
const removed=figma.root.children[2].children[0].children.pop();fail(2,11);figma.root.children[2].children[0].children.push(removed);
if(check(figma).length)process.exit(12);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: toast geometry and tone follow gpui" [] {
    let js = '
const fs=require("fs");
const check=new Function("figma",fs.readFileSync("scripts/design/check-toast.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Default-mode geometry from exported tokens; the 40px message width is a mock text metric.
const data={Cyberpunk:{r:0,ch:16,bits:"0010",h:48,bw:2,sm:8,size:15},Dodai:{r:16,ch:0,bits:"0000",h:48,bw:1,sm:12,size:15},Material:{r:12,ch:0,bits:"0000",h:40,bw:1,sm:8,size:14},Neobrutalism:{r:5,ch:0,bits:"0000",h:40,bw:2,sm:8,size:16},Swiss:{r:0,ch:0,bits:"0000",h:40,bw:1,sm:8,size:15}};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const d=data[s];const vals={"shape/radius":d.r,"shape/chamfer":d.ch,"shape/chamfered-corners":d.bits,"shape/control-height":d.h,"shape/border-width":d.bw,"space/md":16,"space/sm":d.sm,"size/icon-sm":18,"font/size/md":d.size,"color/surface-raised":{a:1},"color/border-strong":{a:1},"color/success":{a:1},"color/text":{a:1}};return Object.entries(vals).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}));});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const make=s=>{const d=data[s], cut=d.ch>0, inset=cut?0:d.bw,w=20+inset+18+d.sm+40+16+inset;const icon={name:"Tone icon",type:"FRAME",width:18,height:18,x:20+inset,y:(d.h-18)/2,fills:[],children:[{type:"VECTOR",fills:paint(s,"color/success"),strokes:[]}]}, label={type:"TEXT",characters:"Saved",width:40,height:24,x:20+inset+18+d.sm,y:(d.h-24)/2,fontSize:d.size,lineHeight:{unit:"PERCENT",value:161.80339887498948},fills:paint(s,"color/text")}, bar={type:"RECTANGLE",name:"Tone bar",layoutPositioning:"ABSOLUTE",width:4,height:d.h-2*inset,x:inset,y:inset,fills:paint(s,"color/success")};const t={name:"Toast",type:"FRAME",width:w,height:d.h,layoutMode:"HORIZONTAL",layoutSizingHorizontal:"HUG",layoutSizingVertical:"FIXED",primaryAxisAlignItems:"MIN",counterAxisAlignItems:"CENTER",paddingLeft:20+inset,paddingRight:16+inset,paddingTop:0,paddingBottom:0,itemSpacing:d.sm,cornerRadius:d.r,fills:paint(s,"color/surface-raised"),strokes:paint(s,"color/border-strong"),strokeWeight:d.bw,strokeAlign:"INSIDE",children:[icon,label,bar]};if(cut){t.fills=[];t.strokes=[];t.children.unshift({type:"VECTOR",width:102,height:48,fills:paint(s,"color/surface-raised"),strokes:paint(s,"color/border-strong"),strokeWeight:2,strokeAlign:"INSIDE",vectorPaths:[{data:"M0 0L102 0L102 0L102 32L86 48L0 48L0 48L0 0Z"}]});}return t;};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(s=>({name:s+" / Components",children:[make(s)]}))}};
const toast=i=>figma.root.children[i].children[0],child=(i,n)=>toast(i).children.find(x=>x.name===n),fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
if(check(figma).length)process.exit(1);
const vec=toast(0).children[0],path=vec.vectorPaths[0].data;vec.vectorPaths[0].data="M0 0L102 0Z";fail(0,2);vec.vectorPaths[0].data=path;
toast(1).cornerRadius=24;fail(1,3);toast(1).cornerRadius=16;
toast(2).fills=paint("Material","color/surface");fail(2,4);toast(2).fills=paint("Material","color/surface-raised");
toast(3).strokeWeight=1;fail(3,5);toast(3).strokeWeight=2;
toast(4).paddingLeft=20;fail(4,6);toast(4).paddingLeft=21;
child(0,"Tone bar").x=2;fail(0,7);child(0,"Tone bar").x=0;
child(1,"Tone bar").height=48;fail(1,8);child(1,"Tone bar").height=46;
child(2,"Tone icon").children[0].fills=paint("Material","color/text");fail(2,9);child(2,"Tone icon").children[0].fills=paint("Material","color/success");
const label=toast(3).children.find(x=>x.type==="TEXT");label.x-=8;fail(3,10);label.x+=8;
toast(4).layoutSizingHorizontal="FIXED";fail(4,11);toast(4).layoutSizingHorizontal="HUG";
child(2,"Tone icon").y+=1;fail(2,14);child(2,"Tone icon").y-=1;
child(0,"Tone bar").fills=paint("Cyberpunk","color/text");fail(0,12);child(0,"Tone bar").fills=paint("Cyberpunk","color/success");
if(check(figma).length)process.exit(13);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: dialog geometry and typography follow gpui" [] {
    let js = '
const fs=require("fs");
const check=new Function("figma",fs.readFileSync("scripts/design/check-dialog.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Default mode expectations are independent of the builder.
const data={Cyberpunk:{corners:["square","square","cut:16","square"],radius:0,sm:8,lg:18,md:15,upper:true},Dodai:{corners:["round:28","round:28","round:28","round:28"],radius:28,sm:12,lg:18,md:15},Material:{corners:["round:28","round:28","round:28","round:28"],radius:28,sm:8,lg:18,md:14,tonal:true},Neobrutalism:{corners:["round:5","round:5","round:5","round:5"],radius:5,sm:8,lg:20,md:16},Swiss:{corners:["square","square","square","square"],radius:0,sm:8,lg:19,md:15}};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const d=data[s];const vals={"look/tonal":!!d.tonal,"font/label-case":d.upper?"uppercase":"none","font/size/lg":d.lg,"font/size/md":d.md,"space/sm":d.sm,"space/md":16,"space/lg":24};["tl","tr","br","bl"].forEach((q,i)=>vals["shape/dialog-corner-"+q]=d.corners[i]);return [...Object.entries(vals).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}})),...["color/text","color/text-muted","color/on-surface-variant"].map(name=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:{a:1}}}))]});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const make=s=>{const d=data[s],title={type:"TEXT",characters:"Dialog title",x:24,y:24,height:32,textCase:d.upper?"UPPER":"ORIGINAL",fontSize:d.tonal?24:d.lg,fills:paint(s,"color/text")};const bodyText={type:"TEXT",characters:"Dialog body text explaining the choice.",fontSize:d.tonal?14:d.md,fills:paint(s,d.tonal?"color/on-surface-variant":"color/text-muted")};if(d.tonal){title.lineHeight={unit:"PIXELS",value:32};bodyText.lineHeight={unit:"PIXELS",value:20}}const body={type:"FRAME",name:"Body",x:24,y:72,width:372,height:20,layoutMode:"VERTICAL",layoutSizingHorizontal:"FILL",layoutSizingVertical:"HUG",itemSpacing:d.sm,fills:[],children:[bodyText]};const a={type:"TEXT",characters:"Cancel",width:50,x:262-d.sm};const b={type:"TEXT",characters:"Confirm",width:60,x:312};const acts={type:"FRAME",name:"Actions",x:24,y:108,width:372,height:28,layoutMode:"HORIZONTAL",layoutSizingHorizontal:"FILL",layoutSizingVertical:"HUG",primaryAxisAlignItems:"MAX",itemSpacing:d.sm,fills:[],children:[a,b]};const dlg={type:"COMPONENT",name:"Dialog",width:420,height:160,layoutMode:"VERTICAL",layoutSizingHorizontal:"FIXED",layoutSizingVertical:"HUG",itemSpacing:16,paddingLeft:24,paddingRight:24,paddingTop:24,paddingBottom:24,cornerRadius:d.radius,children:[title,body,acts]};if(s==="Cyberpunk")dlg.children.unshift({type:"VECTOR",width:420,height:160,vectorPaths:[{data:"M0 0L420 0L420 0L420 144L404 160L0 160L0 160L0 0Z"}]});return dlg;};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(s=>({name:s+" / Feedback",children:[make(s)]}))}};
const dialog=i=>figma.root.children[i].children[0];const child=(i,n)=>dialog(i).children.find(x=>x.name===n);const title=i=>dialog(i).children.find(x=>x.type==="TEXT");const body=i=>child(i,"Body").children[0];const fail=(i,code)=>{if(!check(figma).some(e=>e.startsWith(systems[i]+":")))process.exit(code)};
if(check(figma).length)process.exit(1);
dialog(4).width=520;fail(4,2);dialog(4).width=420;
dialog(0).children[0].vectorPaths[0].data="M0 0L420 0L420 0L420 140L400 160L0 160L0 160L0 0Z";fail(0,3);dialog(0).children[0].vectorPaths[0].data="M0 0L420 0L420 0L420 144L404 160L0 160L0 160L0 0Z";
dialog(1).cornerRadius=16;fail(1,4);dialog(1).cornerRadius=28;
dialog(3).paddingTop=16;fail(3,5);dialog(3).paddingTop=24;
title(2).lineHeight.value=28;fail(2,6);title(2).lineHeight.value=32;
body(2).fills=paint("Material","color/text-muted");fail(2,7);body(2).fills=paint("Material","color/on-surface-variant");
child(1,"Actions").children[1].x-=3;fail(1,8);child(1,"Actions").children[1].x+=3;
child(4,"Actions").primaryAxisAlignItems="MIN";fail(4,9);child(4,"Actions").primaryAxisAlignItems="MAX";
title(0).textCase="ORIGINAL";fail(0,10);title(0).textCase="UPPER";
child(3,"Body").itemSpacing=12;fail(3,11);child(3,"Body").itemSpacing=8;
child(2,"Body").y+=4;fail(2,12);child(2,"Body").y-=4;
if(check(figma).length)process.exit(13);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: select trigger geometry and rest paint follow gpui" [] {
    let js = '
const fs=require("fs");
const check=new Function("figma",fs.readFileSync("scripts/design/check-select.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Default mode expectations: height, font size, padding, stroke, input corners and inferred x offsets.
const data={
 Cyberpunk:{h:48,size:15,pad:8,bw:2,corners:["square","square","cut:16","square"],radius:0,x:8,arrow:174},
 Dodai:{h:48,size:15,pad:12,bw:1,corners:["round:16","round:16","round:16","round:16"],radius:16,x:13,arrow:169},
 Material:{h:40,size:14,pad:8,bw:1,corners:["round:4","round:4","square","square"],radius:4,x:9,arrow:173},
 Neobrutalism:{h:40,size:16,pad:8,bw:2,corners:["round:5","round:5","round:5","round:5"],radius:5,x:10,arrow:172},
 Swiss:{h:40,size:15,pad:8,bw:1,corners:["square","square","square","square"],radius:0,x:9,arrow:173}
};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const d=data[s];const vals={"shape/control-height":d.h,"shape/border-width":d.bw,"space/sm":d.pad,"font/size/md":d.size,"size/icon-sm":18};["tl","tr","br","bl"].forEach((q,i)=>vals["shape/input-corner-"+q]=d.corners[i]);return [...Object.entries(vals).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}})),...["kit/select-bg","kit/select-border","color/text-disabled","color/text-muted"].map(name=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:{a:1}}}))];});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const make=s=>{const d=data[s],label={name:"Placeholder",type:"TEXT",characters:"Choose…",width:60,height:24,x:d.x,y:(d.h-24)/2,layoutPositioning:"ABSOLUTE",fontSize:d.size,lineHeight:{unit:"PERCENT",value:(1+Math.sqrt(5))*50},fills:paint(s,"color/text-disabled")},icon={name:"Chevron",type:"FRAME",width:18,height:18,x:d.arrow,y:(d.h-18)/2,layoutPositioning:"ABSOLUTE",fills:[],children:[{type:"VECTOR",fills:paint(s,"color/text-muted"),strokes:[]}]},field={type:"FRAME",name:"Select",width:200,height:d.h,cornerRadius:d.radius,fills:paint(s,"kit/select-bg"),strokes:paint(s,"kit/select-border"),strokeWeight:d.bw,strokeAlign:"INSIDE",children:[label,icon]};if(s==="Cyberpunk"){field.fills=[];field.strokes=[];field.children.unshift({type:"VECTOR",width:200,height:48,fills:paint(s,"kit/select-bg"),strokes:paint(s,"kit/select-border"),strokeWeight:2,strokeAlign:"INSIDE",vectorPaths:[{data:"M0 0L200 0L200 0L200 32L184 48L0 48L0 48L0 0Z"}]});}return field;};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(s=>({name:s+" / Components",children:[make(s)]}))}};
if(check(figma).length)process.exit(1);
const field=i=>figma.root.children[i].children[0],label=i=>field(i).children.find(x=>x.name==="Placeholder"),icon=i=>field(i).children.find(x=>x.name==="Chevron"),fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
const vec=field(0).children[0],path=vec.vectorPaths[0].data;vec.vectorPaths[0].data="M0 0L200 0Z";fail(0,2);vec.vectorPaths[0].data=path;
label(0).x=10;fail(0,3);label(0).x=8;
field(1).cornerRadius=24;fail(1,4);field(1).cornerRadius=16;
field(2).strokes=paint("Material","kit/select-bg");fail(2,5);field(2).strokes=paint("Material","kit/select-border");
field(3).strokeWeight=1;fail(3,6);field(3).strokeWeight=2;
label(4).fontSize=14;fail(4,7);label(4).fontSize=15;
label(2).fills=paint("Material","color/text-muted");fail(2,8);label(2).fills=paint("Material","color/text-disabled");
icon(1).x=168;fail(1,9);icon(1).x=169;
icon(4).children[0].fills=paint("Swiss","color/text-disabled");fail(4,10);icon(4).children[0].fills=paint("Swiss","color/text-muted");
icon(3).width=16;fail(3,11);icon(3).width=18;
field(4).fills=paint("Swiss","kit/select-border");fail(4,12);field(4).fills=paint("Swiss","kit/select-bg");
label(1).lineHeight.value=145;fail(1,13);label(1).lineHeight.value=(1+Math.sqrt(5))*50;
if(check(figma).length)process.exit(14);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: menu and tooltip geometry and paint" [] {
    let js = '
const fs=require("fs");
const check=new Function("figma",fs.readFileSync("scripts/design/check-menu.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Default mode expectations are explicit, not computed from the fixture builder.
const data={
 Cyberpunk:{xs:4,sm:8,md:16,bw:2,control:48,size:15,small:13,tonal:false,radius:0,chamfer:16,bits:"0010",corners:["square","square","cut:16","square"],mc:0,mb:1,pad:6,rh:38.4,mh:90.8,slot:14,tipw:58,tiph:29,tw:42,th:21,tx:8,ty:4,tr:0,uppercase:true},
 Dodai:{xs:8,sm:12,md:16,bw:1,control:48,size:15,small:13,tonal:false,radius:16,chamfer:0,bits:"0000",corners:["round:16","round:16","round:16","round:16"],mc:16,mb:0,pad:10,rh:38.4,mh:100.8,slot:15.4,tipw:68,tiph:39,tw:42,th:21,tx:13,ty:9,tr:16,uppercase:false},
 Material:{xs:4,sm:8,md:16,bw:1,control:40,size:14,small:13,tonal:true,radius:12,chamfer:0,bits:"0000",corners:["round:4","round:4","round:4","round:4"],mc:4,mb:0,pad:6,rh:48,mh:110,slot:14,tipw:58,tiph:24,tw:42,th:21,tx:8,ty:0,tr:4,uppercase:false},
 Neobrutalism:{xs:4,sm:8,md:16,bw:2,control:40,size:16,small:14,tonal:false,radius:5,chamfer:0,bits:"0000",corners:["round:5","round:5","round:5","round:5"],mc:5,mb:1,pad:8,rh:32,mh:82,slot:14,tipw:65,tiph:35,tw:45,th:23,tx:10,ty:6,tr:5,uppercase:false},
 Swiss:{xs:4,sm:8,md:16,bw:1,control:40,size:15,small:13,tonal:false,radius:0,chamfer:0,bits:"0000",corners:["square","square","square","square"],mc:0,mb:1,pad:7,rh:32,mh:80,slot:14,tipw:60,tiph:31,tw:42,th:21,tx:9,ty:5,tr:0,uppercase:true}
};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const c=data[s], vals={"look/tonal":c.tonal,"space/xs":c.xs,"space/sm":c.sm,"space/md":c.md,"shape/border-width":c.bw,"shape/control-height":c.control,"size/menu-row-min-height":c.rh,"shape/radius":c.radius,"shape/chamfer":c.chamfer,"shape/chamfered-corners":c.bits,"font/size/md":c.size,"font/size/sm":c.small,"font/label-case":c.uppercase?"uppercase":"none","size/icon-sm":18,"size/icon":24,"kit/popup-bg":{a:1},"kit/popup-border":{a:c.mb},"kit/tooltip-bg":{a:1},"kit/tooltip-fg":{a:1},"color/border-strong":{a:1},"color/text":{a:1},"color/text-muted":{a:1}};["tl","tr","br","bl"].forEach((q,i)=>{vals["shape/menu-corner-"+q]=c.corners[i];vals["shape/tooltip-corner-"+q]=c.tonal?"round:4":c.corners[i]});return Object.entries(vals).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}));});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}],percent={unit:"PERCENT",value:(1+Math.sqrt(5))*50};
const make=s=>{const c=data[s],row=(title,w,key)=>{const slot={name:"Check slot",type:"FRAME",x:16,width:c.slot,height:1},label={type:"TEXT",height:20,characters:title,x:16+c.slot+c.sm,width:w-(16+c.slot+c.sm)-16-(key?c.sm+27:0),layoutSizingHorizontal:"FILL",fontSize:c.size,textCase:c.uppercase?"UPPER":"ORIGINAL",lineHeight:c.tonal?{unit:"PIXELS",value:20}:percent,fills:paint(s,"color/text")};const r={type:"FRAME",layoutMode:"HORIZONTAL",width:w,height:c.rh,primaryAxisAlignItems:"MIN",paddingLeft:16,paddingRight:16,paddingTop:c.xs/2,paddingBottom:c.xs/2,itemSpacing:c.sm,fills:[],strokes:[],children:[slot,label]};if(key)r.children.push({type:"TEXT",height:20,characters:"⌘ C",fontSize:c.small,x:w-16-27,width:27,fills:paint(s,"color/text-muted")});return r};
 const a=row("Open",220-2*c.pad,false),b=row("Save",220-2*c.pad,false);a.x=c.pad;a.y=c.pad;b.x=c.pad;b.y=c.pad+c.rh+c.xs/2;
 const menu={type:"FRAME",name:"Menu",width:220,height:c.mh,cornerRadius:c.mc,layoutMode:"VERTICAL",layoutSizingHorizontal:"FIXED",layoutSizingVertical:"HUG",paddingLeft:c.pad,paddingRight:c.pad,paddingTop:c.pad,paddingBottom:c.pad,itemSpacing:c.xs/2,fills:paint(s,"kit/popup-bg"),strokes:c.mb?paint(s,"kit/popup-border"):[],strokeWeight:c.bw,strokeAlign:"INSIDE",children:[a,b]};
 const text={type:"TEXT",characters:"Tooltip",width:c.tw,height:c.th,x:c.tx,fontSize:c.small,lineHeight:percent,fills:paint(s,"kit/tooltip-fg")};
 const tip={type:"FRAME",name:"Tooltip / DodaiTooltip",width:c.tipw,height:c.tiph,cornerRadius:c.tr,layoutMode:"HORIZONTAL",layoutSizingHorizontal:"HUG",layoutSizingVertical:"HUG",paddingLeft:c.tx,paddingRight:c.tx,paddingTop:c.ty,paddingBottom:c.ty,fills:paint(s,"kit/tooltip-bg"),strokes:c.tonal?[]:paint(s,"color/border-strong"),strokeWeight:c.bw,strokeAlign:"INSIDE",children:[text]};
 if(s==="Cyberpunk"){menu.fills=[];menu.strokes=[];menu.children.unshift({type:"VECTOR",width:220,height:90.8,vectorPaths:[{data:"M0 0L220 0L220 0L220 74.8L204 90.8L0 90.8L0 90.8L0 0Z"}],fills:paint(s,"kit/popup-bg"),strokes:paint(s,"kit/popup-border"),strokeWeight:2,strokeAlign:"INSIDE"});tip.fills=[];tip.strokes=[];tip.children.unshift({type:"VECTOR",width:58,height:29,vectorPaths:[{data:"M0 0L58 0L58 0L58 19.33333333L48.33333333 29L0 29L0 29L0 0Z"}],fills:paint(s,"kit/tooltip-bg"),strokes:paint(s,"color/border-strong"),strokeWeight:2,strokeAlign:"INSIDE"})}
 const item=row("Copy",200,true);item.name="MenuItem";return {name:s+" / Components",children:[menu,item,tip]};};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(make)}};
const fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
if(check(figma).length){console.log(check(figma));process.exit(1)}
const menu=i=>figma.root.children[i].children[0],item=i=>figma.root.children[i].children[1],tip=i=>figma.root.children[i].children[2],rows=i=>menu(i).children.filter(n=>n.type==="FRAME");
const vec=menu(0).children[0],path=vec.vectorPaths[0].data;vec.vectorPaths[0].data="M0 0L220 0Z";fail(0,2);vec.vectorPaths[0].data=path;
rows(1)[1].y=50;fail(1,3);rows(1)[1].y=52.4;
menu(2).cornerRadius=12;fail(2,4);menu(2).cornerRadius=4;
menu(3).strokeWeight=1;fail(3,5);menu(3).strokeWeight=2;
item(4).children[0].width=20;fail(4,6);item(4).children[0].width=14;
const ink=tip(2).children[0].fills;tip(2).children[0].fills=paint("Material","kit/tooltip-bg");fail(2,7);tip(2).children[0].fills=ink;
tip(1).paddingLeft=12;fail(1,8);tip(1).paddingLeft=13;
item(0).children[2].x=0;fail(0,9);item(0).children[2].x=157;
if(check(figma).length)process.exit(10);
// An override is a minimum, including the content-dominant case.
const min=vars.find(v=>v.id==="Dodaisize/menu-row-min-height"), mr=rows(1), it=item(1), mm=menu(1);
min.valuesByMode.base=50;fail(1,11);mr.forEach(r=>r.height=50);it.height=50;mm.height=124;mr[1].y=64;
if(check(figma).length)process.exit(12);
min.valuesByMode.base=5;mr.forEach(r=>{r.children[1].height=31;r.height=39});it.children[1].height=31;it.height=39;mm.height=102;mr[1].y=53;
if(check(figma).length)process.exit(13);
mr[0].height=5;fail(1,14);mr[0].height=39;
min.valuesByMode.base=38.4;mr.forEach(r=>{r.children[1].height=20;r.height=38.4});it.children[1].height=20;it.height=38.4;mm.height=100.8;mr[1].y=52.4;
if(check(figma).length)process.exit(15);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: button variants geometry and paints" [] {
    let js = '
const fs=require("fs");
const check=new Function("figma",fs.readFileSync("scripts/design/check-button.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"],variants=["primary","secondary","outline","outlinesecondary","danger","scrim","ghost"],states=["idle","hovered","pressed","focused","disabled"];
// Default mode fixture values and expected dimensions, independently written from the builder.
const data={Cyberpunk:{height:48,bw:2,pad:16,font:15,upper:true,corners:["square","square","cut:16","square"],radius:0,w0:74,w1:74},Dodai:{height:48,bw:1,pad:24,font:15,upper:false,corners:["round:16","round:16","round:16","round:16"],radius:16,w0:90,w1:92},Material:{height:40,bw:1,pad:24,font:14,upper:false,corners:["round:9999","round:9999","round:9999","round:9999"],radius:20,w0:90,w1:92},Neobrutalism:{height:40,bw:2,pad:16,font:16,upper:false,corners:["round:5","round:5","round:5","round:5"],radius:5,w0:74,w1:78},Swiss:{height:40,bw:1,pad:16,font:15,upper:true,corners:["square","square","square","square"],radius:0,w0:74,w1:76}};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const c=data[s], vals={"shape/control-height":c.height,"shape/border-width":c.bw,"size/button-default-padding":c.pad,"font/size/md":c.font,"font/label-case":c.upper?"uppercase":"none"};["tl","tr","br","bl"].forEach((q,i)=>vals["shape/button-corner-"+q]=c.corners[i]);for(const v of variants)for(const st of states){vals[`button/${v}-${st}-bg`]={a:1};vals[`button/${v}-${st}-fg`]={a:1};vals[`button/${v}-${st}-border`]={a:["outline","outlinesecondary","danger"].includes(v)?1:0}}return Object.entries(vals).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}));});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}], make=(s,v,st)=>{const c=data[s],stroke=["outline","outlinesecondary","danger"].includes(v),cut=s==="Cyberpunk",w=stroke?c.w1:c.w0,pad=c.pad+(stroke&&!cut?c.bw:0),edge=`button/${v}-${st}-border`,label={type:"TEXT",characters:"Button",width:42,height:24,x:pad,y:(c.height-24)/2,fontSize:c.font,textCase:c.upper?"UPPER":"ORIGINAL",lineHeight:{unit:"PERCENT",value:(1+Math.sqrt(5))*50},fills:paint(s,`button/${v}-${st}-fg`)};const node={type:"COMPONENT",name:`Variant=${v}, State=${st}`,width:w,height:c.height,cornerRadius:c.radius,layoutMode:"HORIZONTAL",layoutSizingHorizontal:"HUG",layoutSizingVertical:"FIXED",primaryAxisAlignItems:"CENTER",counterAxisAlignItems:"CENTER",paddingLeft:pad,paddingRight:pad,paddingTop:0,paddingBottom:0,fills:paint(s,`button/${v}-${st}-bg`),strokes:paint(s,edge),strokeWeight:stroke?c.bw:0,strokeAlign:"INSIDE",children:[label]};if(cut){node.fills=[];node.strokes=[];node.children.unshift({type:"VECTOR",width:74,height:48,vectorPaths:[{data:"M0 0L74 0L74 0L74 32L58 48L0 48L0 48L0 0Z"}],fills:paint(s,`button/${v}-${st}-bg`),strokes:paint(s,edge),strokeWeight:stroke?2:0,strokeAlign:"INSIDE"})}return node;};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(s=>({name:s+" / Button",children:[{name:"Button",type:"COMPONENT_SET",children:variants.flatMap(v=>states.map(st=>make(s,v,st)))}]}))}};
if(check(figma).length){console.log(check(figma));process.exit(1)}
const btn=(i,v,st)=>figma.root.children[i].children[0].children.find(n=>n.name===`Variant=${v}, State=${st}`),fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
const cut=btn(0,"primary","idle").children[0],path=cut.vectorPaths[0].data;cut.vectorPaths[0].data="M0 0L82 0Z";fail(0,2);cut.vectorPaths[0].data=path;
const round=btn(1,"primary","idle");round.cornerRadius=24;fail(1,3);round.cornerRadius=16;
const h=btn(2,"secondary","pressed");h.height=48;fail(2,4);h.height=40;
const outline=btn(3,"outline","idle");outline.strokeWeight=1;fail(3,5);outline.strokeWeight=2;
const lab=btn(4,"ghost","focused").children[0],fg=lab.fills;lab.fills=paint("Swiss","button/ghost-idle-fg");fail(4,6);lab.fills=fg;
const border=btn(2,"primary","disabled"),paint0=border.strokes;border.strokes=[];fail(2,7);border.strokes=paint0;
const nodes=figma.root.children[0].children[0].children,missing=nodes.pop();fail(0,8);nodes.push(missing);
// Token mutation and a one-sided padding mutation must both be caught and restored.
const token=vars.find(v=>v.id==="Dodaisize/button-default-padding");token.valuesByMode.base=20;fail(1,10);token.valuesByMode.base=24;
const padded=btn(4,"primary","idle");padded.paddingRight=20;fail(4,11);padded.paddingRight=16;
if(check(figma).length)process.exit(9);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: list tag divider and drawer checked contracts" [] {
    let js = '
const fs=require("fs");const check=new Function("figma",fs.readFileSync("scripts/design/check-lists.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Default mode expectations. Fixture row height 56 is schematic, not a gpui row-height claim.
const data={
 Cyberpunk:{xs:4,sm:8,size:15,tagSize:11,r:0,ch:16,bits:"0010",tag:["square","square","cut:16","square"],tagRadius:0,cap:360,pad:8,gap:8,ih:38.4,ip:16,cg:8,tonal:false,side:0,upper:true},
 Dodai:{xs:8,sm:12,size:15,tagSize:11,r:16,ch:0,bits:"0000",tag:["round:9999","round:9999","round:9999","round:9999"],tagRadius:10.5,cap:320,pad:8,gap:4,ih:48,ip:16,cg:12,tonal:false,side:28,upper:false},
 Material:{xs:4,sm:8,size:14,tagSize:11,r:12,ch:0,bits:"0000",tag:["round:8","round:8","round:8","round:8"],tagRadius:8,cap:360,pad:12,gap:0,ih:56,ip:16,cg:12,tonal:true,side:16,upper:false},
 Neobrutalism:{xs:4,sm:8,size:16,tagSize:12,r:5,ch:0,bits:"0000",tag:["round:5","round:5","round:5","round:5"],tagRadius:5,cap:360,pad:8,gap:8,ih:32,ip:16,cg:8,tonal:false,side:5,upper:false},
 Swiss:{xs:4,sm:8,size:15,tagSize:11,r:0,ch:0,bits:"0000",tag:["square","square","square","square"],tagRadius:0,cap:320,pad:0,gap:0,ih:32,ip:16,cg:12,tonal:false,side:0,upper:true}
};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const d=data[s],val={"space/xs":d.xs,"space/sm":d.sm,"space/md":16,"font/size/xs":d.tagSize,"font/size/md":d.size,"font/label-case":d.upper?"uppercase":"none","look/tonal":d.tonal,"shape/radius":d.r,"shape/chamfer":d.ch,"shape/chamfered-corners":d.bits,"nav/drawer-max-width":d.cap,"nav/container-padding":d.pad,"nav/item-gap":d.gap,"nav/item-padding":d.ip,"nav/item-height":d.ih,"nav/item-content-gap":d.cg};["tl","tr","br","bl"].forEach((q,i)=>{val["shape/tag-corner-"+q]=d.tag[i];val["shape/sidesheet-corner-"+q]=d.side?"round:"+d.side:"square"});return [...Object.entries(val).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}})),...["info","success","warning","danger"].flatMap(t=>["color/"+t,"color/on-"+t+"-solid"]).concat(["kit/row-on-bg","kit/row-off-bg","kit/row-on-fg","kit/row-off-fg","color/border","color/surface","color/surface-container-low"]).map(name=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:{a:1}}}))];});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}],line={unit:"PERCENT",value:(1+Math.sqrt(5))*50};
const tag=(s,t,title)=>{const d=data[s],label={type:"TEXT",characters:title,fontSize:d.tagSize,textCase:d.upper?"UPPER":"ORIGINAL",lineHeight:{...line},fills:paint(s,"color/on-"+t+"-solid")},n={type:"FRAME",width:60,height:21,paddingLeft:d.sm,paddingRight:d.sm,paddingTop:d.xs/2,paddingBottom:d.xs/2,cornerRadius:d.tagRadius,fills:paint(s,"color/"+t),strokes:[],children:[label]};if(s==="Cyberpunk"){n.fills=[];n.children.unshift({type:"VECTOR",width:60,height:21,fills:paint(s,"color/"+t),strokes:[],vectorPaths:[{data:"M0 0L60 0L60 0L60 14L53 21L0 21L0 21L0 0Z"}]});}return n;};
const row=(s,title,on)=>{const d=data[s],st=on?"on":"off",label={type:"TEXT",characters:title,x:16,fontSize:d.tonal?16:d.size,textCase:d.upper?"UPPER":"ORIGINAL",lineHeight:d.tonal?{unit:"PIXELS",value:24}:{...line},fills:paint(s,"kit/row-"+st+"-fg")},r={type:"FRAME",width:280,height:56,paddingLeft:16,paddingRight:16,paddingTop:d.xs/2,paddingBottom:d.xs/2,itemSpacing:d.sm,cornerRadius:d.r,fills:paint(s,"kit/row-"+st+"-bg"),strokes:[],children:[label]};if(s==="Cyberpunk"){r.fills=[];r.children.unshift({type:"VECTOR",width:280,height:56,fills:paint(s,"kit/row-"+st+"-bg"),strokes:[],vectorPaths:[{data:"M0 0L280 0L280 0L280 40L264 56L0 56L0 56L0 0Z"}]});}return r;};
const page=s=>{const d=data[s],a=row(s,"One",true),b=row(s,"Two",false),item=row(s,"Selected row",true);a.y=0;b.y=56+d.xs/2;item.name="ListItem";const rows=[0,1,2].map(i=>({type:"FRAME",width:240-2*d.pad,height:d.ih,x:d.pad,y:d.pad+i*(d.ih+d.gap),paddingLeft:16,paddingRight:16,itemSpacing:d.cg}));return {name:s+" / Components",children:[{type:"FRAME",name:"Tag",children:["info","success","warning","danger"].map((t,i)=>tag(s,t,["Info","Done","Wait","Error"][i]))},{type:"FRAME",name:"List",layoutMode:"VERTICAL",itemSpacing:d.xs/2,children:[a,b]},item,{type:"RECTANGLE",name:"Divider",width:200,height:1,fills:paint(s,"color/border")},{type:"FRAME",name:"ModalDrawer",layoutMode:"VERTICAL",width:240,height:200,paddingLeft:d.pad,paddingRight:d.pad,paddingTop:d.pad,paddingBottom:d.pad,itemSpacing:d.gap,topLeftRadius:0,bottomLeftRadius:0,topRightRadius:d.tonal?d.side:0,bottomRightRadius:d.tonal?d.side:0,fills:paint(s,d.tonal?"color/surface-container-low":"color/surface"),strokes:[],children:rows}]};};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(page)}};
if(check(figma).length)process.exit(1);const obj=(i,j)=>figma.root.children[i].children[j],fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
const vec=obj(0,0).children[0].children[0],path=vec.vectorPaths[0].data;vec.vectorPaths[0].data="M0 0L60 0L60 0L60 10L50 21L0 21L0 21L0 0Z";fail(0,2);vec.vectorPaths[0].data=path;
obj(1,0).children[0].cornerRadius=9999;fail(1,3);obj(1,0).children[0].cornerRadius=10.5;
obj(2,1).itemSpacing=8;fail(2,4);obj(2,1).itemSpacing=2;
obj(3,2).fills=paint("Neobrutalism","kit/row-off-bg");fail(3,5);obj(3,2).fills=paint("Neobrutalism","kit/row-on-bg");
obj(4,3).height=2;fail(4,6);obj(4,3).height=1;
obj(2,4).bottomRightRadius=0;fail(2,7);obj(2,4).bottomRightRadius=16;
obj(0,4).children[1].y=46;fail(0,8);obj(0,4).children[1].y=54.4;
obj(1,4).fills=paint("Dodai","color/surface-container-low");fail(1,9);obj(1,4).fills=paint("Dodai","color/surface");
obj(4,2).paddingLeft=12;fail(4,10);obj(4,2).paddingLeft=16;
obj(2,1).children[1].children.find(n=>n.type==="TEXT").lineHeight.value=20;fail(2,11);obj(2,1).children[1].children.find(n=>n.type==="TEXT").lineHeight.value=24;
if(check(figma).length)process.exit(12);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: fab and icon button contracts" [] {
    let js = '
const fs=require("fs");const check=new Function("figma",fs.readFileSync("scripts/design/check-fabs.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Numeric values and expected paths deliberately do not call production layout helpers.
const data={
 Cyberpunk:{ctrl:48,side:57.6,icon:24.192,small:24,sm:8,bw:2,border:0,ghost:0,font:15,upper:true,corners:["square","square","cut:16","square"],radius:0,iradius:0,extendedWidth:116.192,extPath:"M0 0L116.192 0L116.192 0L116.192 41.6L100.192 57.6L0 57.6L0 57.6L0 0Z",fabPath:"M0 0L57.6 0L57.6 0L57.6 41.6L41.6 57.6L0 57.6L0 57.6L0 0Z",iconPath:"M0 0L48 0L48 0L48 32L32 48L0 48L0 48L0 0Z"},
 Dodai:{ctrl:48,side:57.6,icon:24.192,small:24,sm:12,bw:1,border:0,ghost:0,font:15,upper:false,corners:["round:16","round:16","round:16","round:16"],radius:16,iradius:16,extendedWidth:120.192},
 Material:{ctrl:40,side:56,icon:24,small:20,sm:8,bw:1,border:0,ghost:0,font:14,upper:false,tonal:true,corners:["round:16","round:16","round:16","round:16"],icorners:["round:9999","round:9999","round:9999","round:9999"],radius:16,iradius:20,extendedWidth:116},
 Neobrutalism:{ctrl:40,side:48,icon:20.16,small:20,sm:8,bw:2,border:1,ghost:1,font:16,upper:false,corners:["round:5","round:5","round:5","round:5"],radius:5,iradius:5,extendedWidth:116.16},
 Swiss:{ctrl:40,side:48,icon:20.16,small:20,sm:8,bw:1,border:1,ghost:0,font:15,upper:true,corners:["square","square","square","square"],radius:0,iradius:0,extendedWidth:114.16}
};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const d=data[s],val={"look/tonal":!!d.tonal,"shape/control-height":d.ctrl,"shape/border-width":d.bw,"space/sm":d.sm,"space/md":16,"space/lg":24,"font/size/md":d.font,"font/label-case":d.upper?"uppercase":"none","kit/fab-bg":{a:1},"kit/fab-fg":{a:1},"kit/fab-border":{a:d.border},"kit/fab-extended-bg":{a:1},"kit/fab-extended-fg":{a:1},"kit/fab-extended-border":{a:d.border},"button/ghost-idle-bg":{a:0},"button/ghost-idle-fg":{a:1},"button/ghost-idle-border":{a:d.ghost},"color/on-surface-variant":{a:1}};["tl","tr","br","bl"].forEach((q,i)=>{val["shape/fab-corner-"+q]=d.corners[i];val["shape/iconbutton-corner-"+q]=(d.icorners||d.corners)[i]});return Object.entries(val).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}));});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}],line={unit:"PERCENT",value:(1+Math.sqrt(5))*50};
const icon=(s,size,x,y,ink)=>({name:"Icon",type:"FRAME",x,y,width:size,height:size,fills:[],strokes:[],children:[{type:"VECTOR",fills:paint(s,ink),strokes:[],children:[]}]});
const base=(s,name,w,h,r,bg,edge,border,path)=>{let n={type:"FRAME",name,width:w,height:h,cornerRadius:r,fills:paint(s,bg),strokes:border?paint(s,edge):[],strokeWeight:data[s].bw,strokeAlign:"INSIDE",children:[]};if(path){n.fills=[];n.strokes=[];n.children.push({type:"VECTOR",width:w,height:h,fills:paint(s,bg),strokes:border?paint(s,edge):[],strokeWeight:data[s].bw,strokeAlign:"INSIDE",vectorPaths:[{data:path}]})}return n};
const page=s=>{let d=data[s],i=base(s,"IconButton",d.ctrl,d.ctrl,d.iradius,"button/ghost-idle-bg","button/ghost-idle-border",d.ghost,d.iconPath),f=base(s,"Fab",d.side,d.side,d.radius,"kit/fab-bg","kit/fab-border",d.border,d.fabPath),e=base(s,"ExtendedFab",d.extendedWidth,d.side,d.radius,"kit/fab-extended-bg","kit/fab-extended-border",d.border,d.extPath);i.children.push(icon(s,d.small,(d.ctrl-d.small)/2,(d.ctrl-d.small)/2,d.tonal?"color/on-surface-variant":"button/ghost-idle-fg"));f.children.push(icon(s,d.icon,(d.side-d.icon)/2,(d.side-d.icon)/2,"kit/fab-fg"));let inset=d.border&&s!=="Cyberpunk"?d.bw:0;e.paddingLeft=16+inset;e.paddingRight=24+inset;e.layoutSizingHorizontal="HUG";e.itemSpacing=d.sm;e.children.push(icon(s,d.icon,e.paddingLeft,(d.side-d.icon)/2,"kit/fab-extended-fg"));e.children.push({type:"TEXT",characters:"Create",x:e.paddingLeft+d.icon+d.sm,y:(d.side-24)/2,width:44,height:24,fontSize:d.font,textCase:d.upper?"UPPER":"ORIGINAL",lineHeight:{...line},fills:paint(s,"kit/fab-extended-fg")});return {name:s+" / Components",children:[i,f,e]};};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(page)}};
if(check(figma).length)process.exit(1);const node=(i,j)=>figma.root.children[i].children[j],fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
let v=node(0,1).children[0],p=v.vectorPaths[0].data;v.vectorPaths[0].data="M0 0L57.6 0Z";fail(0,2);v.vectorPaths[0].data=p;
node(1,2).itemSpacing=8;fail(1,3);node(1,2).itemSpacing=12;
let ic=node(2,0).children[0];ic.children[0].fills=paint("Material","button/ghost-idle-fg");fail(2,4);ic.children[0].fills=paint("Material","color/on-surface-variant");
node(3,1).strokeWeight=1;fail(3,5);node(3,1).strokeWeight=2;
node(4,2).paddingRight=20;fail(4,6);node(4,2).paddingRight=25;
node(2,2).children[1].x+=2;fail(2,7);node(2,2).children[1].x-=2;
node(3,0).cornerRadius=20;fail(3,8);node(3,0).cornerRadius=5;
node(1,1).children[0].width=30;fail(1,9);node(1,1).children[0].width=24.192;
if(check(figma).length)process.exit(10);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def main [] { run-tests }

def "test design build: field rest recipes and geometry" [] {
    let js = '
const fs=require("fs");const check=new Function("figma",fs.readFileSync("scripts/design/check-fields.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// The dimensions and default-mode inputs are independently written, not read from the builder.
const data={
 Cyberpunk:{ctrl:48,bw:2,sm:8,md:16,font:15,xl:24,radius:0,ch:16,bits:"0010",corners:["square","square","cut:16","square"],ir:0,cw:50.4,chh:62.4,pw:264,ph:48,cut:16,offset:8},
 Dodai:{ctrl:48,bw:1,sm:12,md:16,font:15,xl:24,radius:16,ch:0,bits:"0000",corners:["round:16","round:16","round:16","round:16"],ir:16,cw:50.4,chh:62.4,pw:264,ph:48,cut:0,offset:13},
 Material:{ctrl:40,bw:1,sm:8,md:16,font:14,xl:24,radius:12,ch:0,bits:"0000",corners:["round:4","round:4","square","square"],ir:4,cw:42,chh:52,pw:220,ph:56,cut:0,offset:9},
 Neobrutalism:{ctrl:40,bw:2,sm:8,md:16,font:16,xl:24,radius:5,ch:0,bits:"0000",corners:["round:5","round:5","round:5","round:5"],ir:5,cw:42,chh:52,pw:220,ph:40,cut:0,offset:10},
 Swiss:{ctrl:40,bw:1,sm:8,md:16,font:15,xl:24,radius:0,ch:0,bits:"0000",corners:["square","square","square","square"],ir:0,cw:42,chh:52,pw:220,ph:40,cut:0,offset:9}
};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const c=data[s],v={"shape/control-height":c.ctrl,"shape/border-width":c.bw,"shape/radius":c.radius,"shape/chamfer":c.ch,"shape/chamfered-corners":c.bits,"space/sm":c.sm,"space/md":c.md,"font/size/md":c.font,"font/size/xl":c.xl,"look/tonal":s==="Material","look/floating-label":s==="Material"};["tl","tr","br","bl"].forEach((q,i)=>v["shape/input-corner-"+q]=c.corners[i]);["kit/select-bg","kit/select-border","kit/select-fg","color/text","color/surface-container-high"].forEach(n=>v[n]={a:1});return Object.entries(v).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}));});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}],phi=(1+Math.sqrt(5))*50;
const make=s=>{const c=data[s],cut=!!c.cut,shape=(name,w,h,r,bg,edge)=>{const n={name,type:"FRAME",width:w,height:h,cornerRadius:r,fills:paint(s,bg),strokes:edge?paint(s,edge):[],strokeWeight:c.bw,strokeAlign:"INSIDE",children:[]};if(cut){n.fills=[];n.strokes=[];n.children.push({type:"VECTOR",width:w,height:h,fills:paint(s,bg),strokes:paint(s,edge),strokeWeight:c.bw,strokeAlign:"INSIDE",vectorPaths:[{data:`M0 0L${w} 0L${w} 0L${w} ${h-16}L${w-16} ${h}L0 ${h}L0 ${h}L0 0Z`}]})}return n};
 const text=(content,x,y,lh,ink)=>({name:"Field text",type:"TEXT",characters:content,width:32,height:24,x,y,layoutPositioning:"ABSOLUTE",fontSize:c.font,lineHeight:{unit:"PIXELS",value:lh},fills:ink?paint(s,ink):[]});
 const combo=shape("Combobox",200,c.ctrl,c.ir,"kit/select-bg","kit/select-border");combo.children.push(text("Typ",c.offset,(c.ctrl-24)/2,Math.round(c.font*1.45),"kit/select-fg"));
 const otp={name:"OtpInput",type:"FRAME",layoutMode:"HORIZONTAL",itemSpacing:c.sm,children:[]};for(let i=0;i<4;i++){const cell=shape("Cell",c.cw,c.chh,c.ir,"kit/select-bg","kit/select-border");cell.x=i*(c.cw+c.sm);if(i<2)cell.children.push({type:"TEXT",characters:String(i+4),width:12,height:32,x:(c.cw-12)/2,y:(c.chh-32)/2,fontSize:c.xl,lineHeight:{unit:"PERCENT",value:phi},fills:paint(s,"color/text")});otp.children.push(cell)}
 const picker=(name)=>{const n=shape(name,c.pw,c.ph,c.ir,"kit/select-bg","kit/select-border");n.children.push(text(name==="DateInput"?"Date":"Time",c.offset,(c.ph-Math.round(c.font*1.45))/2+(cut?0:c.bw),Math.round(c.font*1.4)));return n};
 const tonal=s==="Material",search=shape("SearchBar",280,c.ctrl,tonal?20:c.radius,tonal?"color/surface-container-high":"kit/select-bg",tonal?null:"kit/select-border"),x=c.md+(tonal||cut?0:c.bw),iw=c.font*1.1;search.children.push({name:"Search glyph",type:"FRAME",width:iw,height:iw,x,y:(c.ctrl-iw)/2,layoutPositioning:"ABSOLUTE"},{name:"Search text",type:"TEXT",characters:"Search",width:45,height:24,x:x+iw+c.sm,y:(c.ctrl-24)/2,layoutPositioning:"ABSOLUTE",fontSize:c.font,lineHeight:{unit:"PERCENT",value:phi}});return {name:s+" / Components",children:[combo,otp,picker("DateInput"),picker("TimeInput"),search]};};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(make)}};
const fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
if(check(figma).length){console.log(check(figma));process.exit(1)}
const node=(i,j)=>figma.root.children[i].children[j],cell=(i,j)=>node(i,1).children[j];
let a=node(0,0).children[0],p=a.vectorPaths[0].data;a.vectorPaths[0].data="M0 0L1 0Z";fail(0,2);a.vectorPaths[0].data=p;
a=cell(1,1);a.x+=1;fail(1,3);a.x-=1;
a=node(2,2);a.height=40;fail(2,4);a.height=56;
a=cell(3,0);a.strokeWeight=1;fail(3,5);a.strokeWeight=2;
a=node(4,4).children[1];a.x+=2;fail(4,6);a.x-=2;
a=node(2,4);p=a.fills;a.fills=paint("Material","kit/select-bg");fail(2,7);a.fills=p;
a=node(1,0).children[0];p=a.fills;a.fills=paint("Dodai","color/text");fail(1,8);a.fills=p;
a=cell(0,0).children[1];a.fontSize=18;fail(0,9);a.fontSize=24;
if(check(figma).length)process.exit(10);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: breadcrumb and status bar contracts" [] {
    let js = '
const fs=require("fs");const check=new Function("figma",fs.readFileSync("scripts/design/check-toolbars.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
const data={Cyberpunk:{sm:8,md:16,font:13,bw:2,px:16,py:4,upper:true},Dodai:{sm:12,md:16,font:13,bw:1,px:16,py:8,upper:false},Material:{sm:8,md:16,font:13,bw:1,px:16,py:4,upper:false},Neobrutalism:{sm:8,md:16,font:14,bw:2,px:16,py:4,upper:false},Swiss:{sm:8,md:16,font:13,bw:1,px:16,py:4,upper:true}};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const d=data[s],val={"space/sm":d.sm,"space/md":d.md,"font/size/sm":d.font,"font/label-case":d.upper?"uppercase":"none","shape/border-width":d.bw,"kit/status-bar-pad-x":d.px,"kit/status-bar-pad-y":d.py};for(const n of ["color/link","color/text-disabled","color/text","kit/status-bar-fg","kit/status-bar-bg","kit/status-bar-border"])val[n]={a:1};return Object.entries(val).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}))});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}],line={unit:"PERCENT",value:(1+Math.sqrt(5))*50};
function page(s){const d=data[s];let x=0;const crumb=["Home","/","Library","/","Data"].map((n,i)=>{const a={type:"TEXT",characters:n,x,width:20,fontSize:d.font,textCase:i%2===0&&d.upper?"UPPER":"ORIGINAL",lineHeight:{...line},fills:paint(s,["color/link","color/text-disabled","color/link","color/text-disabled","color/text"][i])};x+=20+d.sm;return a});
const group=(a,b,x)=>({type:"FRAME",layoutMode:"HORIZONTAL",x,width:40+d.bw+2*d.md,itemSpacing:d.md,children:[{type:"TEXT",characters:a,x:0,width:20,fontSize:d.font,lineHeight:{...line},fills:paint(s,"kit/status-bar-fg")},{type:"RECTANGLE",x:20+d.md,width:d.bw,height:d.font,fills:paint(s,"kit/status-bar-border")},{type:"TEXT",characters:b,x:20+2*d.md+d.bw,width:20,fontSize:d.font,lineHeight:{...line},fills:paint(s,"kit/status-bar-fg")}]});
return {name:s+" / Components",children:[{type:"FRAME",name:"Breadcrumb",layoutMode:"HORIZONTAL",itemSpacing:d.sm,children:crumb},{type:"FRAME",name:"StatusBar",layoutMode:"HORIZONTAL",width:420,paddingLeft:d.px,paddingRight:d.px,paddingTop:d.py+d.bw,paddingBottom:d.py,fills:paint(s,"kit/status-bar-bg"),strokes:[],children:[group("Ready","Ln 12, Col 4",d.px),group("UTF-8","Rust",420-d.px-40-d.bw-2*d.md),{type:"RECTANGLE",name:"Top rule",x:0,y:0,width:420,height:d.bw,fills:paint(s,"kit/status-bar-border")}]}]}}
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(page)}};if(check(figma).length)process.exit(1);const node=(i,j)=>figma.root.children[i].children[j],fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
node(0,0).children[2].fills=paint("Cyberpunk","color/text");fail(0,2);node(0,0).children[2].fills=paint("Cyberpunk","color/link");
node(1,0).itemSpacing=8;fail(1,3);node(1,0).itemSpacing=12;
node(2,1).children[2].height=3;fail(2,4);node(2,1).children[2].height=1;
node(3,1).children[0].children[1].x=0;fail(3,5);node(3,1).children[0].children[1].x=36;
node(4,1).children[1].x=0;fail(4,6);node(4,1).children[1].x=331;
node(0,0).children[0].textCase="ORIGINAL";fail(0,7);node(0,0).children[0].textCase="UPPER";
if(check(figma).length)process.exit(8);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: navigation geometry contracts" [] {
    let js = '
const fs=require("fs"),check=new Function("figma",fs.readFileSync("scripts/design/check-navbars.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Independently specified default-mode token values and a 15 px schematic label height.
const data={Cyberpunk:{pad:8,ih:38.4,ip:16,gap:8,cg:8,icon:18,max:360,rw:80,iw:84,h:48,lg:8,bh:80,bi:92,r:0,ch:16,bits:"0010",pill:false},Dodai:{pad:8,ih:48,ip:16,gap:4,cg:12,icon:24,max:320,rw:80,iw:56,h:32,lg:4,bh:72,bi:56,r:16,ch:0,bits:"0000",pill:false},Material:{pad:12,ih:56,ip:16,gap:0,cg:12,icon:24,max:360,rw:80,iw:56,h:32,lg:4,bh:80,bi:64,r:12,ch:0,bits:"0000",pill:true},Neobrutalism:{pad:8,ih:32,ip:16,gap:8,cg:8,icon:18,max:360,rw:80,iw:70,h:40,lg:8,bh:80,bi:78,r:5,ch:0,bits:"0000",pill:false},Swiss:{pad:0,ih:32,ip:16,gap:0,cg:12,icon:18,max:320,rw:72,iw:72,h:40,lg:6,bh:64,bi:72,r:0,ch:0,bits:"0000",pill:false}};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{let d=data[s],v={"nav/container-padding":d.pad,"nav/item-height":d.ih,"nav/item-padding":d.ip,"nav/item-gap":d.gap,"nav/item-content-gap":d.cg,"nav/icon-size":d.icon,"nav/drawer-max-width":d.max,"nav/rail-width":d.rw,"nav/indicator-w":d.iw,"nav/indicator-h":d.h,"nav/rail-label-gap":d.lg,"nav/bar-height":d.bh,"nav/bar-indicator-width":d.bi,"nav/pill":d.pill,"shape/radius":d.r,"shape/chamfer":d.ch,"shape/chamfered-corners":d.bits};return Object.entries(v).map(([name,value])=>({name,variableCollectionId:s,valuesByMode:{base:value}}))});
function shape(d,n){n.cornerRadius=d.pill&&d.r>0?n.height/2:Math.min(d.r,n.height/2);if(d.ch){let c=Math.min(d.ch,Math.min(n.width,n.height)/3);n.children.unshift({type:"VECTOR",vectorPaths:[{data:`M0 0L${n.width} 0L${n.width} 0L${n.width} ${n.height-c}L${n.width-c} ${n.height}L0 ${n.height}L0 ${n.height}L0 0Z`}]})}return n}
function dest(d,w,iw,selected){let icon={name:"Navigation icon",width:d.icon,height:d.icon,x:(iw-d.icon)/2,y:(d.h-d.icon)/2},indicator={name:"Indicator",width:iw,height:d.h,x:(w-iw)/2,y:0,children:[icon]};if(selected)shape(d,indicator);let label={name:"Destination label",width:36,height:15,x:(w-36)/2,y:d.h+d.lg};return {name:"Destination",width:w,height:d.h+d.lg+15,itemSpacing:d.lg,children:[indicator,label]}}
function row(d,w,selected,icon){let label={name:"Row label",x:d.ip+(icon?d.icon+d.cg:0)},children=icon?[{name:"Navigation icon",width:d.icon,height:d.icon,x:d.ip},label]:[label],r={type:"FRAME",width:w,height:d.ih,paddingLeft:d.ip,paddingRight:d.ip,itemSpacing:d.cg,children};return selected?shape(d,r):r}
function page(s){let d=data[s],cell=(360-2*d.pad)/3,bd=[0,1,2].map(i=>{let n=dest(d,cell,d.bi,i===0);n.x=d.pad+i*cell;n.y=d.pad;return n}),rd=[0,1,2].map(i=>{let n=dest(d,d.rw,d.iw,i===0);n.x=0;n.y=d.pad+i*(n.height+d.pad);return n}),rows=[0,1,2].map(i=>{let n=row(d,240-2*d.pad,i===0,false);n.x=d.pad;n.y=d.pad+i*(d.ih+d.gap);return n});return {name:s+" / Components",children:[{type:"FRAME",name:"NavigationBar",width:360,height:d.bh,paddingLeft:d.pad,paddingRight:d.pad,paddingTop:d.pad,paddingBottom:d.pad+d.lg,children:bd},{type:"FRAME",name:"NavigationRail",width:d.rw,paddingTop:d.pad,paddingBottom:d.pad,itemSpacing:d.pad,children:rd},{type:"FRAME",name:"NavigationDrawer",width:240,paddingLeft:d.pad,paddingRight:d.pad,paddingTop:d.pad,paddingBottom:d.pad,itemSpacing:d.gap,children:rows},{...row(d,200,true,true),name:"NavigationItem"}]}}
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(page)}};
if(check(figma).length){console.log(check(figma));process.exit(1)}const obj=(i,j)=>figma.root.children[i].children[j],fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
let ind=obj(0,0).children[0].children[0],vec=ind.children[0],path=vec.vectorPaths[0].data;vec.vectorPaths[0].data="M0 0L1 0Z";fail(0,2);vec.vectorPaths[0].data=path;
obj(1,1).children[1].y++;fail(1,3);obj(1,1).children[1].y--;
obj(2,0).children[0].children[0].cornerRadius=12;fail(2,4);obj(2,0).children[0].children[0].cornerRadius=16;
obj(3,2).children[1].height=40;fail(3,5);obj(3,2).children[1].height=32;
obj(4,3).children.find(x=>x.name==="Row label").x=42;fail(4,6);obj(4,3).children.find(x=>x.name==="Row label").x=46;
obj(0,0).paddingBottom=8;fail(0,7);obj(0,0).paddingBottom=16;
if(check(figma).length)process.exit(8);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: unselected color picker and toolbar" [] {
    let js = '
const fs=require("fs"),check=new Function("figma",fs.readFileSync("scripts/design/check-pickers.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
const data={Cyberpunk:{ctrl:48,xs:4,sm:8,r:0,ch:16,bits:"0010",bw:2,font:13,corners:["square","square","cut:16","square"],side:38.4,sc:12.8,w:156,h:40,tc:13.3333333333,tr:0,inset:0},Dodai:{ctrl:48,xs:8,sm:12,r:16,ch:0,bits:"0000",bw:1,font:13,corners:["round:16","round:16","round:16","round:16"],side:38.4,sc:0,w:178,h:50,tc:0,tr:16,inset:1},Material:{ctrl:40,xs:4,sm:8,r:12,ch:0,bits:"0000",bw:1,font:13,corners:["round:9999","round:9999","round:9999","round:9999"],side:32,sc:0,w:156,h:64,tc:0,tr:32,inset:0},Neobrutalism:{ctrl:40,xs:4,sm:8,r:5,ch:0,bits:"0000",bw:2,font:14,corners:["round:5","round:5","round:5","round:5"],side:32,sc:0,w:160,h:44,tc:0,tr:5,inset:2},Swiss:{ctrl:40,xs:4,sm:8,r:0,ch:0,bits:"0000",bw:1,font:13,corners:["square","square","square","square"],side:32,sc:0,w:158,h:42,tc:0,tr:0,inset:1}};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"})),colors=["primary","secondary","tertiary","info","success","warning","danger"];
const vars=systems.flatMap(s=>{const d=data[s],v={"shape/control-height":d.ctrl,"space/xs":d.xs,"space/sm":d.sm,"shape/radius":d.r,"shape/chamfer":d.ch,"shape/chamfered-corners":d.bits,"shape/border-width":d.bw,"font/size/sm":d.font,"look/tonal":s==="Material"};["tl","tr","br","bl"].forEach((q,i)=>v["shape/toolbar-corner-"+q]=d.corners[i]);for(const n of [...colors.map(c=>"color/"+c),"color/border","color/text-muted","kit/toolbar-bg"])v[n]={a:1};v["kit/toolbar-border"]={a:s==="Material"?0:1};return Object.entries(v).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}))});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}],line={unit:"PERCENT",value:(1+Math.sqrt(5))*50};
function shape(s,w,h,r,cut,bg,edge){const d=data[s],n={type:"FRAME",width:w,height:h,cornerRadius:r,fills:paint(s,bg),strokes:edge?paint(s,edge):[],strokeWeight:d.bw,strokeAlign:"INSIDE",children:[]};if(cut){n.fills=[];n.strokes=[];n.children.push({type:"VECTOR",width:w,height:h,vectorPaths:[{data:`M0 0 L${w} 0 L${w} 0 L${w} ${h-cut} L${w-cut} ${h} L0 ${h} L0 ${h} L0 0 Z`}],fills:paint(s,bg),strokes:edge?paint(s,edge):[],strokeWeight:d.bw,strokeAlign:"INSIDE"})}return n}
function page(s){const d=data[s];const swatches=colors.map((c,i)=>({...shape(s,d.side,d.side,d.r,d.sc,"color/"+c,"color/border"),name:"Swatch",x:i*(d.side+d.xs)}));const row={name:"Swatch row",type:"FRAME",layoutMode:"HORIZONTAL",itemSpacing:d.xs,height:d.side,children:swatches};const label={name:"Readout",type:"TEXT",characters:"—",fontSize:d.font,lineHeight:{...line},fills:paint(s,"color/text-muted"),x:0,y:d.side+d.sm};const picker={name:"ColorPicker",type:"FRAME",layoutMode:"VERTICAL",itemSpacing:d.sm,children:[row,label]};const toolbar={...shape(s,d.w,d.h,d.tr,d.tc,"kit/toolbar-bg",s==="Material"?null:"kit/toolbar-border"),name:"Toolbar"};for(let i=0;i<4;i++)toolbar.children.push({name:"Action",width:32,height:32,x:d.sm+d.inset+i*(32+d.xs),y:(d.h-32)/2});return {name:s+" / Components",children:[picker,toolbar]}}
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(page)}};if(check(figma).length){console.log(check(figma));process.exit(1)}const obj=(i,j)=>figma.root.children[i].children[j],fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
let cell=obj(0,0).children[0].children[0],vec=cell.children[0],p=vec.vectorPaths[0].data;vec.vectorPaths[0].data="M0 0 L1 0Z";fail(0,2);vec.vectorPaths[0].data=p;
cell=obj(1,0).children[0].children[1];cell.x++;fail(1,3);cell.x--;
let bar=obj(2,1);bar.cornerRadius=4;fail(2,4);bar.cornerRadius=32;
cell=obj(3,0).children[0].children[0];p=cell.strokes;cell.strokes=paint("Neobrutalism","color/text-muted");fail(3,5);cell.strokes=p;
bar=obj(4,1);bar.children[1].x++;fail(4,6);bar.children[1].x--;
let label=obj(0,0).children[1];label.characters="12";fail(0,7);label.characters="—";
if(check(figma).length)process.exit(8);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: accordion and timeline contracts" [] {
    let js = '
const fs=require("fs"),check=new Function("figma",fs.readFileSync("scripts/design/check-data.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Default tokens and rounded text-box measurements are independent of the checker.
const data={Cyberpunk:{sm:8,md:16,lg:24,bw:2,ch:16,bits:"0010",r:0,ctrl:48,icon:18,f:15,small:13,th:24,sh:21,upper:true},Dodai:{sm:12,md:16,lg:24,bw:1,ch:0,bits:"0000",r:16,ctrl:48,icon:18,f:15,small:13,th:24,sh:21,upper:false},Material:{sm:8,md:16,lg:24,bw:1,ch:0,bits:"0000",r:12,ctrl:40,icon:18,f:14,small:13,th:23,sh:21,upper:false},Neobrutalism:{sm:8,md:16,lg:24,bw:2,ch:0,bits:"0000",r:5,ctrl:40,icon:18,f:16,small:14,th:26,sh:23,upper:false},Swiss:{sm:8,md:16,lg:24,bw:1,ch:0,bits:"0000",r:0,ctrl:40,icon:18,f:15,small:13,th:24,sh:21,upper:true}};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const d=data[s],v={"space/sm":d.sm,"space/md":d.md,"space/lg":d.lg,"shape/border-width":d.bw,"shape/chamfer":d.ch,"shape/chamfered-corners":d.bits,"shape/radius":d.r,"shape/control-height":d.ctrl,"size/icon-sm":d.icon,"font/size/md":d.f,"font/size/sm":d.small,"font/label-case":d.upper?"uppercase":"none"};for(const n of ["color/border","color/text","color/text-muted","color/primary","color/info","color/border-strong","color/background"])v[n]={a:1};return Object.entries(v).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}))});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}],line={unit:"PERCENT",value:(1+Math.sqrt(5))*50};
function page(s){const d=data[s],cut=!!d.ch,ins=cut?0:d.bw,ht=d.ctrl,h=ht+d.sh+d.md+2*ins;
 const text=(name,characters,size,height,ink,formatted,x)=>({name,type:"TEXT",characters,fontSize:size,height,x,lineHeight:{...line},textCase:formatted&&d.upper?"UPPER":"ORIGINAL",fills:paint(s,ink)});
 const vec=(w,h)=>{let c=Math.min(d.ch,Math.min(w,h)/3);return {type:"VECTOR",x:0,y:0,width:w,height:h,fills:[],strokeWeight:d.bw,vectorPaths:[{data:`M 0 0 L ${w} 0 L ${w} 0 L ${w} ${h-c} L ${w-c} ${h} L 0 ${h} L 0 ${h} L 0 0 Z`}]} };
 let glyph={name:"Accordion glyph",x:d.md,width:d.icon,height:d.icon},title=text("Accordion title","Section",d.f,d.th,"color/primary",true,d.md+d.icon+d.sm),head={name:"Accordion header",x:ins,y:ins,width:280-2*ins,height:ht,paddingLeft:d.md,paddingRight:d.md,itemSpacing:d.sm,children:[glyph,title]},bt=text("Accordion body text","Expanded content",d.small,d.sh,"color/text-muted",false,d.lg+4),body={name:"Accordion body",x:ins,y:ins+ht,width:280-2*ins,height:d.sh+d.md,paddingLeft:d.lg+4,paddingRight:d.lg+4,paddingTop:0,paddingBottom:d.md,children:[bt]};
 let a={type:"FRAME",name:"Accordion",layoutMode:"VERTICAL",width:280,height:h,itemSpacing:0,paddingLeft:ins,paddingRight:ins,paddingTop:ins,paddingBottom:ins,fills:[],strokes:cut?[]:paint(s,"color/border"),strokeWeight:d.bw,cornerRadius:d.r,children:[head,body]};if(cut){let v=vec(280,h);v.strokes=paint(s,"color/border");a.children.unshift(v)}
 let rows=["Created","Shipped","Delivered"].map((label,i)=>{let h=d.th+d.md,t=text("Event title",label,d.f,d.th,"color/text",true,12+d.md),b={name:"Event body",x:0,y:0,height:h,paddingLeft:12+d.md,paddingBottom:d.md,children:[t]},m={name:"Event marker",x:0,y:0,width:12,height:12,cornerRadius:d.r?6:0,fills:cut?[]:paint(s,"color/info"),strokes:[],children:[]};if(cut){let v=vec(12,12);v.fills=paint(s,"color/info");v.strokes=[];m.children.push(v)}let rail={name:"Event rail",x:5,y:12,width:2,height:h-12,fills:paint(s,i<2?"color/border-strong":"color/background")};return {name:"Timeline row",x:0,y:i*h,height:h,itemSpacing:0,children:[b,m,rail]}});
 return {name:s+" / Components",children:[a,{type:"FRAME",name:"Timeline",layoutMode:"VERTICAL",itemSpacing:0,children:rows}]}}
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:systems.map(page)}};
if(check(figma).length){console.log(check(figma));process.exit(1)}const obj=(i,j)=>figma.root.children[i].children[j],fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
let a=obj(0,0),v=a.children[0],path=v.vectorPaths[0].data;v.vectorPaths[0].data="M0 0L1 0Z";fail(0,2);v.vectorPaths[0].data=path;
a=obj(1,0);a.children[0].itemSpacing=8;fail(1,3);a.children[0].itemSpacing=12;
a=obj(2,1).children[0].children[1];a.cornerRadius=4;fail(2,4);a.cornerRadius=6;
a=obj(3,0).children[1];a.paddingLeft=20;fail(3,5);a.paddingLeft=28;
a=obj(4,1).children[1].children[2];a.fills=paint("Swiss","color/background");fail(4,6);a.fills=paint("Swiss","color/border-strong");
a=obj(0,1).children[2];a.y++;fail(0,7);a.y--;
if(check(figma).length)process.exit(8);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: rating and form field rest contracts" [] {
    let js = '
const fs=require("fs"),check=new Function("figma",fs.readFileSync("scripts/design/check-widgets.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Independent default token values and concrete expected layout, not generated by the checker.
const data={Cyberpunk:{xs:4,sm:8,fs:11,lf:13,xl:24,ctrl:48,bw:2,rad:0,cut:16,upper:true,corners:["square","square","cut:16","square"],cx:8},Dodai:{xs:8,sm:12,fs:11,lf:13,xl:22,ctrl:48,bw:1,rad:16,cut:0,upper:false,corners:["round:16","round:16","round:16","round:16"],cx:13},Material:{xs:4,sm:8,fs:11,lf:13,xl:24,ctrl:40,bw:1,rad:4,cut:0,upper:false,corners:["round:4","round:4","square","square"],cx:9},Neobrutalism:{xs:4,sm:8,fs:12,lf:14,xl:26,ctrl:40,bw:2,rad:5,cut:0,upper:false,corners:["round:5","round:5","round:5","round:5"],cx:10},Swiss:{xs:4,sm:8,fs:11,lf:13,xl:26,ctrl:40,bw:1,rad:0,cut:0,upper:true,corners:["square","square","square","square"],cx:9}};
const md={Cyberpunk:15,Dodai:15,Material:14,Neobrutalism:16,Swiss:15};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const d=data[s],v={"space/xs":d.xs,"space/sm":d.sm,"font/size/xs":d.fs,"font/size/sm":d.lf,"font/size/md":md[s],"font/size/xl":d.xl,"shape/control-height":d.ctrl,"shape/border-width":d.bw,"font/label-case":d.upper?"uppercase":"none"};["tl","tr","br","bl"].forEach((q,i)=>v["shape/input-corner-"+q]=d.corners[i]);for(const n of ["color/primary","color/border-strong","color/text","color/text-muted","kit/select-bg","kit/select-border","kit/select-fg"])v[n]={a:1};return Object.entries(v).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}))});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}],line={unit:"PERCENT",value:(1+Math.sqrt(5))*50};
function page(s){const d=data[s];const stars=Array.from({length:5},(_,i)=>({name:"Star",type:"FRAME",width:d.xl,height:d.xl,x:i*(d.xl+d.xs/2),fills:[],strokes:[],children:[{type:"VECTOR",fills:paint(s,i<3?"color/primary":"color/border-strong"),strokes:[]}]}));
const rating={type:"FRAME",name:"Rating",layoutMode:"HORIZONTAL",itemSpacing:d.xs/2,children:stars};
const label={name:"Form label",type:"TEXT",characters:"Label",fontSize:d.lf,textCase:d.upper?"UPPER":"ORIGINAL",lineHeight:{...line},fills:paint(s,"color/text")};
const labelRow={name:"Label row",x:0,y:0,height:21,itemSpacing:d.xs/2,children:[label]};
const input={name:"Form control",type:"FRAME",width:220,height:d.ctrl,x:0,y:0,cornerRadius:d.rad,fills:paint(s,"kit/select-bg"),strokes:paint(s,"kit/select-border"),strokeWeight:d.bw,strokeAlign:"INSIDE",children:[{name:"Field text",type:"TEXT",characters:"Value",height:24,x:d.cx,y:(d.ctrl-24)/2,layoutPositioning:"ABSOLUTE",fontSize:md[s],lineHeight:{unit:"PIXELS",value:Math.round(md[s]*1.45)},fills:paint(s,"kit/select-fg")}]};
if(d.cut){input.fills=[];input.strokes=[];input.children.unshift({type:"VECTOR",width:220,height:d.ctrl,vectorPaths:[{data:`M 0 0 L 220 0 L 220 0 L 220 ${d.ctrl-16} L 204 ${d.ctrl} L 0 ${d.ctrl} L 0 ${d.ctrl} L 0 0 Z`}],fills:paint(s,"kit/select-bg"),strokes:paint(s,"kit/select-border"),strokeWeight:d.bw,strokeAlign:"INSIDE"})}
const controls={name:"Controls",layoutMode:"VERTICAL",x:0,y:21+d.xs,height:d.ctrl,itemSpacing:d.xs,children:[input]};
const help={name:"Form help",type:"TEXT",characters:"Helper text",x:0,y:21+d.ctrl+2*d.xs,fontSize:d.fs,lineHeight:{...line},fills:paint(s,"color/text-muted")};
return {name:s+" / Components",children:[rating,{name:"FormField",type:"FRAME",layoutMode:"VERTICAL",itemSpacing:d.xs,children:[labelRow,controls,help]}]}}
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:systems.map(page)}};
if(check(figma).length){console.log(check(figma));process.exit(1)}const obj=(i,j)=>figma.root.children[i].children[j],fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
let n=obj(0,0).children[0].children[0];n.fills=paint("Cyberpunk","color/text");fail(0,2);n.fills=paint("Cyberpunk","color/primary");
n=obj(1,0).children[2];n.x++;fail(1,3);n.x--;
n=obj(2,1).children[0].children[0];n.fontSize=12;fail(2,4);n.fontSize=13;
n=obj(3,1).children[1].children[0];n.cornerRadius=9;fail(3,5);n.cornerRadius=5;
n=obj(4,1).children[2];n.fills=paint("Swiss","color/text");fail(4,6);n.fills=paint("Swiss","color/text-muted");
n=obj(0,1).children[1].children[0].children[0];let path=n.vectorPaths[0].data;n.vectorPaths[0].data="M0 0L1 0Z";fail(0,7);n.vectorPaths[0].data=path;
if(check(figma).length)process.exit(8);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: banner and rich tooltip contracts" [] {
    let js = '
const fs=require("fs"),check=new Function("figma",fs.readFileSync("scripts/design/check-overlays.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Independent default-token values and serialized bounds, not derived from the checker.
const data={Cyberpunk:{xs:4,sm:8,md:16,bw:2,ch:16,bits:"0010",r:0,f:15,s:13,border:0,bh:40,lw:294,ih:18,ix:326,iy:11,tw:108,th:106,px:16,py:16,tfs:24,tbs:21,tas:21,bodyW:76,actionW:71,gap:4,mt:0},Dodai:{xs:8,sm:12,md:16,bw:1,ch:0,bits:"0000",r:16,f:15,s:13,border:0,bh:48,lw:294,ih:18,ix:326,iy:15,tw:110,th:116,px:17,py:17,tfs:24,tbs:21,tas:21,bodyW:76,actionW:71,gap:8,mt:0},Material:{xs:4,sm:8,md:16,bw:1,ch:0,bits:"0000",r:12,f:14,s:13,border:0,bh:39,lw:294,ih:18,ix:326,iy:10.5,tw:108,th:105,px:16,py:12,tfs:23,tbs:21,tas:21,bodyW:76,actionW:71,gap:4,mt:8},Neobrutalism:{xs:4,sm:8,md:16,bw:2,ch:0,bits:"0000",r:5,f:16,s:14,border:1,bh:46,lw:290,ih:18,ix:324,iy:14,tw:118,th:116,px:18,py:18,tfs:26,tbs:23,tas:23,bodyW:82,actionW:76,gap:4,mt:0},Swiss:{xs:4,sm:8,md:16,bw:1,ch:0,bits:"0000",r:0,f:15,s:13,border:1,bh:42,lw:292,ih:18,ix:325,iy:12,tw:110,th:108,px:17,py:17,tfs:24,tbs:21,tas:21,bodyW:76,actionW:71,gap:4,mt:0}};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const d=data[s],v={"look/tonal":s==="Material","space/xs":d.xs,"space/sm":d.sm,"space/md":d.md,"shape/border-width":d.bw,"shape/chamfer":d.ch,"shape/chamfered-corners":d.bits,"shape/radius":d.r,"size/icon-sm":18,"font/size/md":d.f,"font/size/sm":d.s,"kit/alert-info-banner-border":{a:d.border}};for(const q of ["tl","tr","br","bl"])v["shape/richtooltip-corner-"+q]="round:12";for(const n of ["kit/alert-info-banner-bg","kit/alert-info-banner-fg","kit/tooltip-rich-bg","color/border-strong","color/text","color/text-muted","color/on-surface-variant","color/primary"])v[n]={a:1};return Object.entries(v).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}))});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}],line={unit:"PERCENT",value:161.8034};
function shape(s,name,w,h,bg,edge){let d=data[s],cut=!!d.ch,n={name,type:"FRAME",width:w,height:h,x:0,y:0,cornerRadius:d.r,fills:cut?[]:paint(s,bg),strokes:cut||!edge?[]:paint(s,edge),strokeWeight:d.bw,strokeAlign:"INSIDE",children:[]};if(cut){let c=Math.min(d.ch,h/3);n.children.push({type:"VECTOR",x:0,y:0,width:w,height:h,fills:paint(s,bg),strokes:edge?paint(s,edge):[],strokeWeight:d.bw,strokeAlign:"INSIDE",vectorPaths:[{data:`M 0 0 L ${w} 0 L ${w} 0 L ${w} ${h-c} L ${w-c} ${h} L 0 ${h} L 0 ${h} L 0 0 Z`}]})}return n}
function page(s){const d=data[s],tonal=s==="Material",bi=d.border?d.bw:0;
 let b=shape(s,"Banner",360,d.bh,"kit/alert-info-banner-bg",d.border?"kit/alert-info-banner-border":null);Object.assign(b,{layoutMode:"HORIZONTAL",layoutSizingHorizontal:"FIXED",layoutSizingVertical:"HUG",paddingLeft:16+bi,paddingRight:16+bi,paddingTop:d.sm+bi,paddingBottom:d.sm+bi,itemSpacing:16,primaryAxisAlignItems:"MIN"});
 const text=(name,chars,size,h,w,x,y,ink)=>({name,type:"TEXT",characters:chars,fontSize:size,height:h,width:w,x,y,textCase:"ORIGINAL",lineHeight:{...line},fills:paint(s,ink)});
 let label=text("Banner message","Update available",d.f,d.tfs,d.lw,16+bi,d.sm+bi,"kit/alert-info-banner-fg");label.layoutSizingHorizontal="FILL";b.children.push(label,{name:"Dismiss icon",type:"FRAME",width:18,height:18,x:d.ix,y:d.iy,children:[{type:"VECTOR",fills:paint(s,"kit/alert-info-banner-fg"),strokes:[]}]});
 let t=shape(s,"RichTooltip",d.tw,d.th,"kit/tooltip-rich-bg",tonal?null:"color/border-strong");Object.assign(t,{layoutMode:"VERTICAL",layoutSizingHorizontal:"HUG",layoutSizingVertical:"HUG",paddingLeft:d.px,paddingRight:d.px,paddingTop:d.py,paddingBottom:d.py,itemSpacing:d.gap});
 let a=text("Rich title","Title",d.f,d.tfs,30,d.px,d.py,tonal?"color/on-surface-variant":"color/text"),body=text("Rich body","More details",d.s,d.tbs,d.bodyW,d.px,d.py+d.tfs+d.gap,tonal?"color/on-surface-variant":"color/text-muted"),act=text("Rich action","Learn more",d.s,d.tas,d.actionW,0,d.mt,"color/primary");
 t.children.push(a,body,{name:"Action row",type:"FRAME",x:d.px,y:body.y+d.tbs+d.gap,width:d.actionW,height:d.tas+d.mt,paddingTop:d.mt,children:[act]});return {name:s+" / Components",children:[b,t]}}
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:systems.map(page)}};
if(check(figma).length){console.log(check(figma));process.exit(1)}const obj=(i,j)=>figma.root.children[i].children[j],fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
let n=obj(0,0).children[0],p=n.vectorPaths[0].data;n.vectorPaths[0].data="M0 0L1 0Z";fail(0,2);n.vectorPaths[0].data=p;
n=obj(1,1);n.paddingLeft=16;fail(1,3);n.paddingLeft=17;
n=obj(2,1).children.find(x=>x.name==="Action row");n.paddingTop=0;fail(2,4);n.paddingTop=8;
n=obj(3,0).children.find(x=>x.name==="Banner message");p=n.fills;n.fills=paint("Neobrutalism","color/text");fail(3,5);n.fills=p;
n=obj(4,0).children.find(x=>x.name==="Dismiss icon");n.x++;fail(4,6);n.x--;
n=obj(0,1).children.find(x=>x.name==="Rich body");n.characters="Other";fail(0,7);n.characters="More details";
if(check(figma).length)process.exit(8);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: table and tree default geometry" [] {
    let js = '
const fs=require("fs"),check=new Function("figma",fs.readFileSync("scripts/design/check-table-tree.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Default tokens AND expected absolute layout are independent examples, not checker-generated.
const data={Cyberpunk:{xs:4,sm:8,ctrl:48,fs:13,fm:15,fx:11,upper:true,hy:40.8,ry:[40.8,88.8],dy:[0,48,96],ty:[0,38.4,76.8,115.2],tx:[8,24,24,8],tl:[30,46,46,30],cx:[20,164],dx:[60,200,340]},Dodai:{xs:8,sm:12,ctrl:48,fs:13,fm:15,fx:11,upper:false,hy:40.8,ry:[40.8,88.8],dy:[0,48,96],ty:[0,38.4,76.8,115.2],tx:[12,28,28,12],tl:[38,54,54,38],cx:[24,168],dx:[64,204,344]},Material:{xs:4,sm:8,ctrl:40,fs:13,fm:14,fx:11,upper:false,hy:34,ry:[34,74],dy:[0,40,80],ty:[0,32,64,96],tx:[8,24,24,8],tl:[30,46,46,30],cx:[20,164],dx:[60,200,340]},Neobrutalism:{xs:4,sm:8,ctrl:40,fs:14,fm:16,fx:12,upper:false,hy:34,ry:[34,74],dy:[0,40,80],ty:[0,32,64,96],tx:[8,24,24,8],tl:[30,46,46,30],cx:[20,164],dx:[60,200,340]},Swiss:{xs:4,sm:8,ctrl:40,fs:13,fm:15,fx:11,upper:true,hy:34,ry:[34,74],dy:[0,40,80],ty:[0,32,64,96],tx:[8,24,24,8],tl:[30,46,46,30],cx:[20,164],dx:[60,200,340]}};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const d=data[s],v={"space/xs":d.xs,"space/sm":d.sm,"space/md":16,"shape/control-height":d.ctrl,"size/icon-sm":18,"font/size/sm":d.fs,"font/size/md":d.fm,"font/size/xs":d.fx,"font/label-case":d.upper?"uppercase":"none"};for(const n of ["color/surface-raised","color/text-muted","color/text","color/border","kit/row-off-bg"])v[n]={a:1};return Object.entries(v).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}))});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}],line={unit:"PERCENT",value:161.80339887498948};
function page(s){const d=data[s];const text=(name,str,size,ink,x,format=false)=>({name,type:"TEXT",characters:str,fontSize:size,x,textCase:format&&d.upper?"UPPER":"ORIGINAL",lineHeight:line,fills:paint(s,ink)});
const makeTable=isData=>{const width=isData?420:320,xs=isData?d.dx:d.cx,headers=isData?["Name","Status","Qty"]:["Name","Qty"],vals=isData?[["Alpha","Active","3"],["Beta","Paused","9"],["Gamma","Active","4"]]:[["Alpha","3"],["Beta","9"]];
 const header={name:"Table header",x:0,y:0,width,height:d.hy,fills:paint(s,"color/surface-raised"),children:headers.map((v,i)=>text("Table cell",v,d.fs,"color/text-muted",xs[i],true))};
 const rows=vals.map((r,i)=>({name:"Table row",x:0,y:isData?d.dy[i]:d.ry[i],width,height:d.ctrl,fills:paint(s,"kit/row-off-bg"),children:[{name:"Table row rule",type:"RECTANGLE",x:0,y:0,width,height:1,fills:paint(s,"color/border")},...r.map((v,j)=>text("Table cell",v,d.fm,"color/text",xs[j]))]}));
 const body={name:"Table viewport",x:0,y:d.hy,width:420,height:280,children:rows};
 const footer={name:"Table footer",x:0,y:d.hy+280,width:420,height:d.hy,fills:paint(s,"color/surface-raised"),children:[text("Table footer count","3 of 3 rows",d.fx,"color/text-muted",16),text("Table footer selected","0 selected",d.fx,"color/text-muted",330)]};
 return {name:isData?"DataTable":"Table",type:"FRAME",layoutMode:"VERTICAL",width,itemSpacing:0,children:isData?[header,body,footer]:[header,...rows]};};
 const tree={name:"TreeView",type:"FRAME",layoutMode:"VERTICAL",width:200,itemSpacing:0,children:["src","lib.rs","main.rs","docs"].map((v,i)=>({name:"Tree row",x:0,y:d.ty[i],width:200,height:d.ty[1],fills:paint(s,"kit/row-off-bg"),children:[{name:"Tree chevron slot",x:d.tx[i],width:18,height:18},text("Tree label",v,d.fm,"color/text",d.tl[i])]}))};
 return {name:s+" / Components",children:[makeTable(false),makeTable(true),tree]};}
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:systems.map(page)}};
if(check(figma).length){console.log(check(figma));process.exit(1)}const obj=(i,j)=>figma.root.children[i].children[j],fail=(i,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i])))process.exit(n)};
let n=obj(0,0).children[0];n.height++;fail(0,2);n.height--;
n=obj(1,1).children[0].children[1];n.x++;fail(1,3);n.x--;
n=obj(2,2).children[1].children[0];n.x++;fail(2,4);n.x--;
n=obj(3,0).children[1].children[0];let p=n.fills;n.fills=paint("Neobrutalism","color/text");fail(3,5);n.fills=p;
n=obj(4,1).children[1];n.height=100;fail(4,6);n.height=280;
n=obj(0,2).children[1];n.y++;fail(0,7);n.y--;
if(check(figma).length)process.exit(8);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: popup panels contracts" [] {
    let js = '
const fs=require("fs"),check=new Function("figma",fs.readFileSync("scripts/design/check-popup-sheets.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Independent default tokens and hand-authored panel bounds; mock text dimensions are illustrative.
const data={Cyberpunk:{bw:2,font:15,kind:"cut:16",border:1,pad:16,ph:56,pw:142,hh:56},Dodai:{bw:1,font:15,kind:"round:16",border:0,pad:16,ph:56,pw:142,hh:56},Material:{bw:1,font:14,kind:"round:4",border:0,pad:16,ph:55,pw:142,hh:55},Neobrutalism:{bw:2,font:16,kind:"round:5",border:1,pad:18,ph:62,pw:146,hh:62},Swiss:{bw:1,font:15,kind:"square",border:1,pad:17,ph:58,pw:144,hh:58}};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const d=data[s],v={"space/md":16,"shape/border-width":d.bw,"font/size/md":d.font,"kit/popup-bg":{a:1},"kit/popup-border":{a:d.border},"color/text":{a:1}};for(const q of ["tl","tr","br","bl"])v["shape/menu-corner-"+q]=s==="Cyberpunk"&&q!=="br"?"square":d.kind;return Object.entries(v).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}))});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
function panel(s,name,w,h,text){const d=data[s],cut=s==="Cyberpunk",n={name,type:"FRAME",width:w,height:h,cornerRadius:d.kind.startsWith("round")?Number(d.kind.split(":")[1]):0,fills:cut?[]:paint(s,"kit/popup-bg"),strokes:cut||!d.border?[]:paint(s,"kit/popup-border"),strokeWeight:d.bw,strokeAlign:"INSIDE",layoutMode:"VERTICAL",layoutSizingHorizontal:name==="Popover"?"HUG":"FIXED",layoutSizingVertical:"HUG",paddingLeft:d.pad,paddingRight:d.pad,paddingTop:d.pad,paddingBottom:d.pad,itemSpacing:0,children:[]};
 if(cut)n.children.push({type:"VECTOR",x:0,y:0,width:w,height:h,fills:paint(s,"kit/popup-bg"),strokes:paint(s,"kit/popup-border"),strokeWeight:2,strokeAlign:"INSIDE",vectorPaths:[{data:`M 0 0 L ${w} 0 L ${w} 0 L ${w} ${h-16} L ${w-16} ${h} L 0 ${h} L 0 ${h} L 0 0 Z`}]});
 n.children.push({name:"Popup content",type:"TEXT",characters:text,width:110,height:s==="Material"?23:s==="Neobrutalism"?26:24,x:d.pad,y:d.pad,fontSize:d.font,textCase:"ORIGINAL",lineHeight:{unit:"PERCENT",value:161.8034},fills:paint(s,"color/text")});return n}
const pages=systems.map(s=>({name:s+" / Components",children:[panel(s,"Popover",data[s].pw,data[s].ph,"Anchored content"),panel(s,"HoverCard",260,data[s].hh,"Hover content")]}));
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const fail=(i,name,n)=>{if(!check(figma).some(e=>e.startsWith(systems[i]+": "+name)))process.exit(n)};
if(check(figma).length){console.log(check(figma));process.exit(1)}
let p=pages[0].children[0].children[0],old=p.vectorPaths[0].data;p.vectorPaths[0].data="M0 0 L1 0 Z";fail(0,"Popover",2);p.vectorPaths[0].data=old;
p=pages[1].children[1];p.paddingLeft++;fail(1,"HoverCard",3);p.paddingLeft--;
p=pages[2].children[1];p.width=261;fail(2,"HoverCard",4);p.width=260;
p=pages[3].children[0];old=p.fills;p.fills=paint("Neobrutalism","color/text");fail(3,"Popover",5);p.fills=old;
p=pages[4].children[0].children[0];p.x++;fail(4,"Popover",6);p.x--;
p=pages[2].children[0].children[0];old=p.characters;p.characters="changed";fail(2,"Popover",7);p.characters=old;
if(check(figma).length)process.exit(8);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: pagination and stepper idle contracts" [] {
    let js = "const fs = require('fs');\nconst check = new Function('figma', fs.readFileSync('scripts/design/check-steps-pagination.js','utf8'));\nconst systems = ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];\nconst data = {'shape/control-height':40,'shape/chamfer':0,'shape/chamfered-corners':'0000','shape/radius':0,'shape/border-width':1,'space/sm':8,'space/xs':4,'space/md':16,'font/size/md':14,'font/size/sm':12};\nfor(const variant of ['outline','primary','ghost']) for(const suffix of ['bg','fg','border']) data[`button/${variant}-idle-${suffix}`]={a:1};\nfor(const state of ['done','current','todo']) for(const suffix of ['bg','fg','border']) data[`kit/step-${state}-${suffix}`]={a:1};\nfor(const name of ['color/text-muted','color/border','color/primary']) data[name]={a:1};\nconst collections=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));\nconst vars=collections.flatMap(c=>Object.entries(data).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));\nconst paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];\nconst text=(s,content,font,ink,width)=>({name:'Page label',type:'TEXT',characters:content,fontSize:font,width,height:20,x:(40-width)/2,y:10,fills:paint(s,ink)});\nconst page=s=>{\n  const content=['‹','1','2','3','4','5','…','10','›'];\n  const items=content.map((v,i)=>{\n    if(i===6)return {name:'Page ellipsis',paddingLeft:4,paddingRight:4,children:[text(s,v,14,'color/text-muted',8)]};\n    const kind=i===0||i===8?'outline':i===2?'primary':'ghost', ink=`button/${kind}-idle-fg`, edge=`button/${kind}-idle-border`;\n    return {name:'Page button',width:40,height:40,cornerRadius:0,strokeWeight:1,fills:paint(s,`button/${kind}-idle-bg`),strokes:paint(s,edge),children:[text(s,v,14,ink,i===7?16:8)]};\n  });\n  const states=['done','current','todo'], names=['Cart','Ship','Pay'], widths=[24,32,24];\n  const steps=states.map((state,i)=>{\n    const mark=i===0?{name:'Step mark',type:'FRAME',width:15.6,height:15.6,children:[{fills:paint(s,'kit/step-done-fg')}]}:{name:'Step mark',type:'TEXT',characters:String(i+1),fontSize:12,fills:paint(s,`kit/step-${state}-fg`)};\n    const node={name:'Step node',width:26,height:26,x:0,cornerRadius:0,strokeWeight:1,fills:paint(s,`kit/step-${state}-bg`),strokes:paint(s,`kit/step-${state}-border`),children:[mark]};\n    const label={name:'Step label',type:'TEXT',characters:names[i],fontSize:12,width:widths[i],x:34};\n    return {name:'Step',height:26,width:34+widths[i],children:[node,label]};\n  });\n  const rails=[0,1].map(i=>({name:'Step connector',width:103,height:2,fills:paint(s,'color/border'),children:i===0?[{name:'Connector fill',width:103,height:2,fills:paint(s,'color/primary')}]:[]}));\n  return {name:s+' / Components',children:[{name:'Pagination',type:'FRAME',layoutMode:'HORIZONTAL',itemSpacing:4,children:items},{name:'Stepper',type:'FRAME',layoutMode:'HORIZONTAL',width:420,children:[steps[0],rails[0],steps[1],rails[1],steps[2]]}]};\n};\nconst figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(page)}};\nif(check(figma).length) throw Error('valid '+JSON.stringify(check(figma)));\nconst p=figma.root.children[0].children[0].children[2]; p.height=39;\nif(!check(figma).some(e=>e.startsWith('Cyberpunk')&&e.includes('Pagination'))) throw Error('pagination mutation'); p.height=40;\nconst step=figma.root.children[1].children[1].children[0].children[0]; step.fills=paint('Dodai','kit/step-todo-bg');\nif(!check(figma).some(e=>e.startsWith('Dodai')&&e.includes('Stepper'))) throw Error('step mutation'); step.fills=paint('Dodai','kit/step-done-bg');\nif(check(figma).length) throw Error('not restored');\nconsole.log('step pagination mock mutations and restore passed');\n"
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: date and time picker static geometry" [] {
    let js = '
const fs=require("fs");
const check=new Function("figma",fs.readFileSync("scripts/design/check-date-time-pickers.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const data={"shape/control-height":40,"space/md":16,"space/lg":24,"space/sm":8,"space/xs":4,"font/size/md":16,"font/size/sm":12,"font/size/xl":20,"look/tonal":false,"color/text-muted":0,"color/text":0,"color/on-primary":0,"color/primary":0,"color/surface-raised":0,"button/primary-idle-fg":0,"button/primary-idle-bg":0,"button/ghost-idle-fg":0};
const vars=collections.flatMap(c=>Object.entries({...data,"look/tonal":c.id==="Material"}).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const text=(s,characters,fontSize,ink)=>({type:"TEXT",characters,fontSize,fills:paint(s,ink)});
const pad=(n)=>({paddingLeft:n,paddingRight:n,paddingTop:n,paddingBottom:n});
function page(s) {
  const rows=Array.from({length:6},(_,i)=>({name:`Date week ${i+1}`,itemSpacing:0,children:Array.from({length:7},(_,j)=>{const n=i*7+j-5;return {name:`Date day ${n}`,width:32,height:32,fills:n===12?paint(s,"button/primary-idle-bg"):[],children:n>=1&&n<=31?[text(s,String(n),16,n===12?"button/primary-idle-fg":"button/ghost-idle-fg")]:[]};})}));
  const weekdays={name:"Date weekdays",children:["Mo","Tu","We","Th","Fr","Sa","Su"].map(d=>({width:32,children:[text(s,d,12,"color/text-muted")]}))};
  const date={name:"DatePicker",type:"FRAME",layoutMode:"VERTICAL",...pad(16),itemSpacing:8,children:[{name:"Date header",width:224,height:40},weekdays,{name:"Date grid",layoutMode:"VERTICAL",itemSpacing:2,children:rows}]};
  let time;
  if(s==="Material") { const tile=(n,fill,ink)=>({name:`Time ${n}`,width:96,height:80,cornerRadius:8,fills:paint(s,fill),children:[text(s,n,56,ink)]}); time={name:"TimePicker",type:"FRAME",layoutMode:"VERTICAL",...pad(24),itemSpacing:24,children:[{name:"Time readouts",itemSpacing:4,children:[tile("10","color/primary","color/on-primary"),tile("30","color/surface-raised","color/text")]},{name:"Time dial",width:256,height:256,children:[{type:"ELLIPSE",width:256,height:256,fills:paint(s,"color/surface-raised")}]}]}; }
  else {const col=n=>({type:"FRAME",itemSpacing:4,children:[{width:40,height:40},{name:`Time ${n}`,width:64,height:56,fills:paint(s,"color/surface-raised"),children:[text(s,n,20,"color/text")]},{width:40,height:40}]}); time={name:"TimePicker",type:"FRAME",layoutMode:"VERTICAL",...pad(16),children:[{name:"Time steppers",itemSpacing:8,children:[col("10"),{type:"TEXT"},col("30")]}]};}
  return {name:s+" / Components",children:[date,time]};
}
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(page)}};
if(check(figma).length) process.exit(1);
const row=figma.root.children[0].children[0].children[2].children[0]; row.children[0].width=31;
if(!check(figma).some(e=>e.startsWith("Cyberpunk: DatePicker"))) process.exit(2); row.children[0].width=32;
const dial=figma.root.children[2].children[1].children[1]; dial.width=250;
if(!check(figma).some(e=>e.startsWith("Material: TimePicker"))) process.exit(3); dial.width=256;
if(check(figma).length) process.exit(4);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: range drop and number stepper static contracts" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-range-drop-stepper.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
// Independently transcribed default-token dimensions and expected serialized positions.
const data={Cyberpunk:{xs:4,xl:40,kn:16,th:6,ctrl:48,sm:13,md:15,lg:18,fsxl:24,upper:true,lx:36.8,hx:128.8,sx:52,ix:132.8},Dodai:{xs:8,xl:32,kn:22,th:6,ctrl:48,sm:13,md:15,lg:18,fsxl:22,upper:false,lx:35.6,hx:124.6,sx:56,ix:140.8},Material:{xs:4,xl:32,kn:16,th:6,ctrl:40,sm:13,md:14,lg:18,fsxl:24,upper:false,lx:36.8,hx:128.8,sx:44,ix:112},Neobrutalism:{xs:4,xl:40,kn:20,th:6,ctrl:40,sm:14,md:16,lg:20,fsxl:26,upper:false,lx:36,hx:126,sx:44,ix:112},Swiss:{xs:4,xl:40,kn:14,th:6,ctrl:40,sm:13,md:15,lg:19,fsxl:26,upper:true,lx:37.2,hx:130.2,sx:44,ix:112}};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=systems.flatMap(s=>{const d=data[s],v={'space/xs':d.xs,'space/xl':d.xl,'shape/control-height':d.ctrl,'size/slider-thumb':d.kn,'size/slider-track':d.th,'font/size/sm':d.sm,'font/size/md':d.md,'font/size/xl':d.fsxl,'font/label-case':d.upper?'uppercase':'none','kit/progress-track':{},'kit/progress-fill':{},'color/text':{},'color/text-muted':{}};return Object.entries(v).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}))});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
function page(s){const d=data[s],trackY=(d.kn-2)/2,range={name:'RangeSlider',type:'FRAME',layoutMode:'NONE',width:200,height:d.kn+4,children:[{name:'Range track',width:200,height:d.th,x:0,y:trackY,fills:paint(s,'kit/progress-track')},{name:'Range fill',width:100,height:d.th,x:40,y:trackY,fills:paint(s,'kit/progress-fill')},{name:'Range low',width:d.kn,height:d.kn,x:d.lx,y:d.xs/2},{name:'Range high',width:d.kn,height:d.kn,x:d.hx,y:d.xs/2}]};
const step={name:'NumberStepper',type:'FRAME',layoutMode:'HORIZONTAL',itemSpacing:d.xs,children:[{name:'Decrement',width:d.ctrl,height:d.ctrl,x:0,children:[{name:'Stepper glyph',characters:'−'}]},{name:'Stepper display',width:d.ctrl*1.6,height:d.ctrl,x:d.sx,children:[{name:'Stepper value',characters:'3'}]},{name:'Increment',width:d.ctrl,height:d.ctrl,x:d.ix,children:[{name:'Stepper glyph',characters:'+'}]}]};
const drop={name:'FileDropZone',type:'FRAME',layoutMode:'VERTICAL',itemSpacing:d.xs,paddingLeft:d.xl,paddingRight:d.xl,paddingTop:d.xl,paddingBottom:d.xl,children:[{name:'Drop glyph',characters:'⇪',fontSize:d.fsxl*1.6,fills:paint(s,'color/text-muted')},{name:'Drop title',characters:'Drop files here',fontSize:d.md,textCase:d.upper?'UPPER':'ORIGINAL',fills:paint(s,'color/text')},{name:'Drop hint',characters:'or click to browse',fontSize:d.sm,fills:paint(s,'color/text-muted')}]};return {name:s+' / Components',children:[range,step,drop]}}
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:systems.map(page)}};
const assertClean=()=>{const r=check(figma);if(r.length)throw Error('expected clean: '+r.join('; '))};
function mutate(i,fn,restore){fn();if(!check(figma).some(e=>e.startsWith(systems[i]+':')))throw Error('mutation missed '+systems[i]);restore();assertClean()}
assertClean();
let n=figma.root.children[0].children[0].children[1];mutate(0,()=>n.width=99,()=>n.width=100);
n=figma.root.children[1].children[0].children[2];mutate(1,()=>n.x++,()=>n.x--);
n=figma.root.children[2].children[1].children[1];mutate(2,()=>n.width=56,()=>n.width=64);
n=figma.root.children[3].children[2].children[2];let p=n.fills;mutate(3,()=>n.fills=paint('Neobrutalism','color/text'),()=>n.fills=p);
n=figma.root.children[4].children[2];mutate(4,()=>n.paddingTop=0,()=>n.paddingTop=40);
console.log('range/drop/stepper mock: pass, mutations rejected, restored pass');

'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: overlay menu panel contracts" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-overlay-menus.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
const common={'space/xs':4,'space/sm':8,'space/md':16,'shape/border-width':1,'shape/control-height':40,'size/icon-sm':16,'font/size/md':15,'font/label-case':'normal','kit/popup-bg':{a:1},'kit/popup-border':{a:1},'color/text':{a:1},'shape/menu-corner-tl':'square:0','shape/menu-corner-tr':'square:0','shape/menu-corner-br':'square:0','shape/menu-corner-bl':'square:0'};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=cols.flatMap(c=>Object.entries({...common,'look/tonal':c.name==='Material','size/menu-row-min-height':c.name==='Material'?48:32}).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
function panel(s,labels,width=200) {
 const tonal=s==='Material',rh=tonal?48:32,pad=7;
 const rows=labels.map((label,i)=>({type:'FRAME',layoutMode:'HORIZONTAL',x:7,y:7+i*(rh+2),width:width-14,height:rh,paddingLeft:16,paddingRight:16,paddingTop:2,paddingBottom:2,itemSpacing:8,children:[{name:'Check slot',height:1,width:12.6,x:16},{type:'TEXT',height:20,characters:label,x:36.6,fontSize:tonal?14:15,layoutSizingHorizontal:'FILL',textCase:'ORIGINAL',fills:paint(s,'color/text')}]}));
 return {type:'FRAME',name:'Open menu panel',layoutMode:'VERTICAL',layoutSizingHorizontal:'FIXED',layoutSizingVertical:'HUG',width,height:14+labels.length*rh+(labels.length-1)*2,paddingLeft:7,paddingRight:7,paddingTop:7,paddingBottom:7,itemSpacing:2,cornerRadius:0,fills:paint(s,'kit/popup-bg'),strokes:paint(s,'kit/popup-border'),strokeWeight:1,strokeAlign:'INSIDE',children:rows};
}
const pages=systems.map(s=>{const drop=panel(s,['Edit','Share']),ctx=panel(s,['Open','Rename','Delete']);ctx.name='ContextMenu';const sub=panel(s,['First','Second'],176);sub.name='Menu submenu panel preview';return {name:s+' / Components',children:[{type:'FRAME',name:'DropdownMenu',children:[{type:'FRAME'},drop]},ctx,sub]}});
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
if(check(figma).length)throw Error('valid '+JSON.stringify(check(figma)));
let p=pages[0].children[0].children[1];p.width=180;if(!check(figma).some(e=>e.startsWith('Cyberpunk: DropdownMenu')))throw Error('dropdown width mutation');p.width=200;
p=pages[1].children[1];p.strokes=paint('Dodai','color/text');if(!check(figma).some(e=>e.startsWith('Dodai: ContextMenu')))throw Error('context paint mutation');p.strokes=paint('Dodai','kit/popup-border');
p=pages[2].children[1].children[1];p.y++;if(!check(figma).some(e=>e.startsWith('Material: ContextMenu')))throw Error('row position mutation');p.y--;
if(check(figma).length)throw Error('not restored');
p=pages[4].children[2].children[0];p.height++;if(!check(figma).some(e=>e.startsWith('Swiss: submenu')))throw Error('submenu mutation');p.height--;
const min=vars.find(v=>v.id==='Dodaisize/menu-row-min-height');min.valuesByMode.base=55;
if(!check(figma).some(e=>e.startsWith('Dodai:')))throw Error('minimum mutation accepted');
for(const panel of [pages[1].children[0].children[1],pages[1].children[1],pages[1].children[2]]){panel.height=14+panel.children.length*55+(panel.children.length-1)*2;panel.children.forEach((r,i)=>{r.height=55;r.y=7+i*57})}
if(check(figma).length)throw Error('custom minimum rejected');
min.valuesByMode.base=5;
for(const panel of [pages[1].children[0].children[1],pages[1].children[1],pages[1].children[2]]){panel.height=14+panel.children.length*24+(panel.children.length-1)*2;panel.children.forEach((r,i)=>{r.height=24;r.y=7+i*26})}
if(check(figma).length)throw Error('content minimum rejected');
for(const panel of [pages[1].children[0].children[1],pages[1].children[1],pages[1].children[2]]){panel.height=14+panel.children.length*32+(panel.children.length-1)*2;panel.children.forEach((r,i)=>{r.height=32;r.y=7+i*34})}
min.valuesByMode.base=32;if(check(figma).length)throw Error('not restored after override');
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: static loading contracts" [] {
    let js = r#'
const fs=require('fs');const check=new Function('figma',fs.readFileSync('scripts/design/check-loading-static.js','utf8'));
// Default theme tokens and phase-zero values transcribed independently from gpui.
const data={Cyberpunk:{chamfer:16,bits:'0010',radius:0,border:2,sm:8,tonal:false},Dodai:{chamfer:0,bits:'0000',radius:16,border:1,sm:12,tonal:false},Material:{chamfer:0,bits:'0000',radius:12,border:1,sm:8,tonal:true},Neobrutalism:{chamfer:0,bits:'0000',radius:5,border:2,sm:8,tonal:false},Swiss:{chamfer:0,bits:'0000',radius:0,border:1,sm:8,tonal:false}};
const heights=[20,11.075,12.35,13.625,14.9,16.175,17.45,18.725];
const alphas=[1,0.25625,0.3625,0.46875,0.575,0.68125,0.7875,0.89375];
const cols=Object.keys(data).map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=cols.flatMap(c=>{const d=data[c.id],v={'shape/chamfer':d.chamfer,'shape/chamfered-corners':d.bits,'shape/radius':d.radius,'shape/border-width':d.border,'space/sm':d.sm,'look/tonal':d.tonal,'color/primary':{a:1},'color/text':{a:1},'color/surface-raised':{a:1},'kit/progress-track':{a:1},'kit/progress-fill':{a:1},'kit/progress-border':{a:1}};return Object.entries(v).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}}))});
const paint=(s,n,a=1)=>[{opacity:a,boundVariables:{color:{id:s+n}}}];
function shape(s,name,w,h,ink,edge,r,opacity=1){const d=data[s];const n={name,type:'FRAME',x:0,y:0,width:w,height:h,cornerRadius:r,fills:paint(s,ink,opacity),strokes:edge?paint(s,edge):[],strokeWeight:d.border,strokeAlign:'INSIDE',children:[]};if(d.chamfer){const cut=Math.min(d.chamfer,Math.min(w,h)/3);n.cornerRadius=0;n.fills=[];n.strokes=[];n.children.push({type:'VECTOR',x:0,y:0,width:w,height:h,vectorPaths:[{data:`M 0 0 L ${w} 0 L ${w} 0 L ${w} ${h-cut} L ${w-cut} ${h} L 0 ${h} L 0 ${h} L 0 0 Z`}],fills:paint(s,ink,opacity),strokes:edge?paint(s,edge):[],strokeWeight:d.border,strokeAlign:'INSIDE'});}return n;}
function page(s){const d=data[s];const spin={name:'Spinner',type:'FRAME',width:53,height:20,children:heights.map((h,i)=>{const n=shape(s,'Spinner bar '+(i+1),4,h,'color/primary',null,Math.min(d.radius,1),alphas[i]);n.x=i*7;n.y=20-h;return n})};
const size=d.tonal?48:56,weight=d.tonal?4:5,start=-Math.PI/2,gap=weight*1.5/(size/2-weight/2);
const ellipse=(name,ink,st,en)=>({name,type:'ELLIPSE',width:size,height:size,x:0,y:0,fills:[],strokes:paint(s,ink),strokeWeight:weight,strokeAlign:'INSIDE',arcData:{startingAngle:st,endingAngle:en}});
const circ={name:'CircularProgress',type:'FRAME',width:size,height:size,children:[ellipse('Circular track','kit/progress-track',d.tonal?start+Math.PI*1.2+gap:0,d.tonal?start+Math.PI*2-gap:Math.PI*2),ellipse('Circular fill','kit/progress-fill',start,start+Math.PI*1.2),{name:'Circular label',type:'TEXT',characters:'60%',width:24,height:20,x:(size-24)/2,y:(size-20)/2,fontSize:size*.26,fills:paint(s,'color/text')}]};
const skel=shape(s,'Skeleton',200,14,'color/surface-raised',null,Math.min(d.radius,3.5));const h=d.sm+2;const ind=shape(s,'IndeterminateBar',220,h,'kit/progress-track','kit/progress-border',d.radius>0?h/2:0);const seg=shape(s,'segment',66,h,'kit/progress-fill',null,d.radius>0?h/2:0);seg.x=34.1;seg.y=0;ind.children.push(seg);return {name:s+' / Components',children:[spin,circ,skel,ind]};}
const pages=Object.keys(data).map(page),figma={root:{children:pages},variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars}};
function pass(){const e=check(figma);if(e.length)throw Error(JSON.stringify(e))}function fail(s,n){if(!check(figma).some(e=>e.startsWith(s+': '+n)))throw Error('mutation missed '+s+' '+n)}
pass();let x=pages[0].children[0].children[0];x.x++;fail('Cyberpunk','Spinner');x.x--;
x=pages[1].children[1].children[1];const stroke=x.strokes;x.strokes=paint('Dodai','kit/progress-track');fail('Dodai','CircularProgress');x.strokes=stroke;
x=pages[2].children[2];x.cornerRadius++;fail('Material','Skeleton');x.cornerRadius--;
x=pages[3].children[3].children[0];x.x++;fail('Neobrutalism','IndeterminateBar');x.x--;
x=pages[4].children[1].children[1].arcData;x.endingAngle+=.2;fail('Swiss','CircularProgress');x.endingAngle-=.2;pass();
console.log('static loading mock passed, mutations rejected and restored');
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: property grid static contracts" [] {
    let js = r#'
const fs = require('fs');
const check = new Function('figma', fs.readFileSync('scripts/design/check-widgets-static.js','utf8'));
const systems = ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
const cols = systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const data = {'kit/property-grid-pad-x':16,'kit/property-grid-pad-y':4,'space/md':16,'font/size/sm':13,'shape/border-width':2,'kit/property-grid-fg':0,'kit/property-grid-border':0,'color/text-muted':0};
const vars=cols.flatMap(c=>Object.entries(data).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const pairs=[['Name','Wall-01'],['Layer','Structure'],['Length','4.20 m'],['Height','2.60 m']];
const text=(s,t,ink,x)=>({type:'TEXT',characters:t,fontSize:13,lineHeight:{unit:'PERCENT',value:161.803398875},fills:paint(s,ink),x});
const page=s=>({name:s+' / Components',children:[{name:'PropertyGrid',type:'FRAME',layoutMode:'VERTICAL',width:320,itemSpacing:0,fills:[],children:pairs.map(([k,v],i)=>{const label=text(s,k,'color/text-muted',0),val=text(s,v,'kit/property-grid-fg',147.2);const column={name:'Label column',x:16,width:115.2,children:[label]};const content={name:'Row content',layoutMode:'HORIZONTAL',width:320,height:29,paddingLeft:16,paddingRight:16,paddingTop:4,paddingBottom:4,itemSpacing:16,children:[column,val]};const rule={name:'Row rule',width:320,height:2,y:29,fills:paint(s,'kit/property-grid-border')};return {name:'Property row',layoutMode:'VERTICAL',width:320,x:0,children:i<3?[content,rule]:[content]}})}]});
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:systems.map(page)}};
const verify=()=>{const out=check(figma);if(out.length)throw Error('valid '+JSON.stringify(out))};
verify();const row=figma.root.children[0].children[0].children[0];row.children[0].children[0].width=128;
if(!check(figma).some(e=>e.startsWith('Cyberpunk')))throw Error('width mutation passed');row.children[0].children[0].width=115.2;
row.children[1].fills=paint('Cyberpunk','color/text-muted');
if(!check(figma).some(e=>e.startsWith('Cyberpunk')))throw Error('paint mutation passed');row.children[1].fills=paint('Cyberpunk','kit/property-grid-border');verify();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: content and indicator static contracts" [] {
    let js = r#'
const fs=require('fs');const check=new Function('figma',fs.readFileSync('scripts/design/check-content-indicators.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
const data={'space/xs':4,'space/sm':8,'space/md':16,'font/size/sm':12,'font/size/xs':10,'size/badge-min':20,'size/chip-pad':6,'color/surface-raised':{},'color/text-muted':{},'color/text-disabled':{},'color/text':{},'kit/count-danger-fg':{},'kit/count-danger-bg':{}};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=cols.flatMap(c=>Object.entries(data).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const fill=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const pages=systems.map(s=>{const rows=['fn main() {','    run();','}'].map((line,i)=>({name:'Code row',minHeight:19.2,children:[{name:'Line gutter',width:22,children:[{characters:String(i+1),width:7,x:7,fills:fill(s,'color/text-disabled')}]},{name:'Code text',paddingLeft:4,children:[{characters:line,fontSize:12,fills:fill(s,'color/text')}]}]}));return {name:s+' / Components',children:[{type:'FRAME',name:'CodeBlock',width:320,fills:fill(s,'color/surface-raised'),children:[{name:'Code header',paddingLeft:16,paddingTop:4,children:[{name:'Copy label',characters:'Copy',fontSize:10,x:284,y:4,width:20,fills:fill(s,'color/text-muted')}]},{name:'Code body',paddingTop:8,paddingBottom:8,children:rows}]},{name:'IconBadge',type:'FRAME',width:40,height:40,children:[{name:'Badge child',width:40,height:40},{name:'Count badge',x:26,y:-6,width:20,height:20,paddingLeft:6,paddingRight:6,fills:fill(s,'kit/count-danger-bg'),children:[{type:'TEXT',characters:'3',fontSize:10,fills:fill(s,'kit/count-danger-fg')}]}]}]}});
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
if(check(figma).length)throw Error('valid '+JSON.stringify(check(figma)));
const row=pages[0].children[0].children[1].children[0];row.minHeight=18;if(!check(figma).some(e=>e.includes('CodeBlock')))throw Error('row');row.minHeight=19.2;
const badge=pages[2].children[1].children[1];badge.x=25;if(!check(figma).some(e=>e.includes('IconBadge')))throw Error('badge');badge.x=26;
const old=badge.fills;badge.fills=fill('Material','color/text');if(!check(figma).some(e=>e.includes('IconBadge')))throw Error('paint');badge.fills=old;
if(check(figma).length)throw Error('restore');console.log('content mock pass, mutations rejected, restored pass');

'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: stopped stopwatch and timer readouts" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-time-readouts.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
// Independent example dimensions, not sourced from the generator.
const data={Cyberpunk:{md:20,sm:8,ctrl:48,xxl:32},Dodai:{md:16,sm:8,ctrl:48,xxl:28},Material:{md:16,sm:8,ctrl:40,xxl:28},Neobrutalism:{md:16,sm:8,ctrl:40,xxl:30},Swiss:{md:16,sm:8,ctrl:40,xxl:30}};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=cols.flatMap(c=>{const d=data[c.id];return Object.entries({'space/md':d.md,'space/sm':d.sm,'shape/control-height':d.ctrl,'font/size/xxl':d.xxl,'color/text':{a:1}}).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}}));});
const paint=s=>[{boundVariables:{color:{id:s+'color/text'}}}];
const text=(s,name,characters,fontSize,width,height)=>({name,type:'TEXT',characters,fontSize,width,height,fills:paint(s)});
const controls=(s,p,labels)=>({name:p+' controls',layoutMode:'HORIZONTAL',itemSpacing:data[s].sm,children:labels.map(x=>({name:p+' control',height:data[s].ctrl,children:[{characters:x}]}))});
const page=s=>{const d=data[s];const read=text(s,'Stopwatch readout','00:00.00',d.xxl*1.4,140,50);const sw={name:'Stopwatch',type:'FRAME',layoutMode:'VERTICAL',itemSpacing:d.md,fills:[],children:[read,controls(s,'Stopwatch',['Start','Lap','Reset'])]};const label=text(s,'Timer readout','01:00',32,80,40);label.x=40;label.y=60;const ring={name:'Timer ring',type:'ELLIPSE',width:160,height:160,x:0,y:0,strokeWeight:7};const dial={name:'Timer dial',layoutMode:'NONE',width:160,height:160,children:[ring,label]};const timer={name:'Timer',type:'FRAME',layoutMode:'VERTICAL',itemSpacing:d.md,fills:[],children:[dial,controls(s,'Timer',['−1 min','Start','Reset','+1 min'])]};return {name:s+' / Components',children:[sw,timer]};};
const pages=systems.map(page),figma={root:{children:pages},variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars}};
const fail=(i,name)=>{if(!check(figma).some(e=>e.startsWith(systems[i]+': '+name)))throw Error('mutation missed '+name)};
if(check(figma).length)throw Error('valid '+JSON.stringify(check(figma)));
let n=pages[0].children[0].children[0]; n.characters='00:01.00';fail(0,'Stopwatch');n.characters='00:00.00';
n=pages[1].children[1].children[0].children[0];n.strokeWeight=8;fail(1,'Timer');n.strokeWeight=7;
n=pages[2].children[0].children[0];const p=n.fills;n.fills=[];fail(2,'Stopwatch');n.fills=p;
n=pages[3].children[1].children[1];n.itemSpacing++;fail(3,'Timer');n.itemSpacing--;
n=pages[4].children[1].children[0].children[1];n.x++;fail(4,'Timer');n.x--;
if(check(figma).length)throw Error('not restored');
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: panel split pane scroll area static contracts" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-layout-containers.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const data={'space/lg':24,'space/sm':8,'font/size/md':15,'font/size/sm':13,'size/bar-thickness':6,'font/label-case':'normal','color/text':0,'color/border-strong':0};
const vars=cols.flatMap(c=>Object.entries({...data,'font/label-case':c.id==='Cyberpunk'?'uppercase':'normal'}).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const pad=n=>({paddingLeft:n,paddingRight:n,paddingTop:n,paddingBottom:n});
const text=(s,content,font,token)=>({type:'TEXT',characters:content,fontSize:font,textCase:'ORIGINAL',fills:paint(s,token)});
const page=s=>{
 const title=text(s,'Panel',13,'color/text-muted');title.textCase=s==='Cyberpunk'?'UPPER':'ORIGINAL';
 const panel={type:'FRAME',name:'Panel',layoutMode:'VERTICAL',width:240,height:160,...pad(24),itemSpacing:8,children:[title,text(s,'Container surface',15,'color/text')]};
 const pane=(name,w,x)=>({name,width:w,height:200,x,y:0,clipsContent:true,...pad(8),fills:[]});
 const handle={name:'Split handle',width:6,height:200,x:160,y:0,fills:paint(s,'color/border-strong'),children:[]};
 const split={type:'FRAME',name:'SplitPane',layoutMode:'NONE',width:320,height:200,fills:[],children:[pane('First pane',160,0),handle,pane('Second pane',154,166)]};
 const viewport={name:'Scroll viewport',layoutMode:'VERTICAL',width:200,height:240,x:0,y:0,clipsContent:true,fills:[],...pad(0),itemSpacing:0,children:['Row one','Row two','Row three'].map(t=>text(s,t,15,'color/text'))};
 const area={type:'FRAME',name:'ScrollArea',layoutMode:'NONE',width:200,height:240,clipsContent:true,fills:[],children:[viewport]};
 return {name:s+' / Components',children:[panel,split,area]};
};
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:systems.map(page)}};
const valid=()=>{const errors=check(figma);if(errors.length)throw Error('valid '+JSON.stringify(errors))};
const reject=(system,part)=>{if(!check(figma).some(e=>e.startsWith(system+': '+part)))throw Error('mutation missed '+part)};
valid();
const p=figma.root.children[0].children[0];p.paddingLeft=16;reject('Cyberpunk','Panel');p.paddingLeft=24;
const h=figma.root.children[1].children[1].children[1];h.fills=paint('Dodai','color/text');reject('Dodai','SplitPane');h.fills=paint('Dodai','color/border-strong');
const v=figma.root.children[2].children[2].children[0];v.height=110;reject('Material','ScrollArea');v.height=240;
valid();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: tag field default static contracts" [] {
    let js = r#'
const fs = require('fs');
const check = new Function('figma', fs.readFileSync('scripts/design/check-picker-composites.js', 'utf8'));
const systems = ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss'];
const collections = systems.map(s => ({name:s, id:s, defaultModeId:'base'}));
const data = {'look/tonal':false, 'space/sm':8, 'space/md':16, 'space/xs':4,
  'shape/control-height':40, 'shape/border-width':1, 'font/size/sm':12, 'font/label-case':'normal',
  'kit/select-bg':{a:1}, 'kit/select-border':{a:1}, 'kit/chip-off-bg':{a:1},
  'kit/chip-off-fg':{a:1}, 'kit/chip-off-border':{a:1}};
const vars = collections.flatMap(c => Object.entries({...data, 'look/tonal':c.id==='Material'}).map(([name,value]) => ({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint = (s,n) => [{boundVariables:{color:{id:s+n}}}];
const page = s => {
  const chip = (label,x) => ({name:'Tag chip',type:'FRAME',x,width:60,height:s==='Material'?32:28,paddingLeft:16,paddingRight:16,itemSpacing:8,
    fills:paint(s,'kit/chip-off-bg'),strokes:paint(s,'kit/chip-off-border'),strokeWeight:1,strokeAlign:'INSIDE',
    children:[{name:'Tag label',type:'TEXT',characters:label,fontSize:s==='Material'?14:12,textCase:'ORIGINAL',fills:paint(s,'kit/chip-off-fg')}]});
  const root={name:'TagField',type:'FRAME',width:260,height:s==='Material'?48:44,layoutMode:'HORIZONTAL',itemSpacing:4,
    paddingLeft:8,paddingRight:8,paddingTop:8,paddingBottom:8,
    fills:paint(s,'kit/select-bg'),strokes:paint(s,'kit/select-border'),strokeWeight:1,strokeAlign:'INSIDE',children:[chip('alpha',8),chip('beta',72)]};
  return {name:s+' / Components',children:[root]};
};
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(page)}};
const pass=()=>{const e=check(figma); if(e.length)throw Error('valid '+JSON.stringify(e));};
pass();
const root=figma.root.children[0].children[0]; root.paddingTop=9;
if(!check(figma).some(e=>e.startsWith('Cyberpunk')))throw Error('padding mutation passed'); root.paddingTop=8;
root.children[1].x=71; if(!check(figma).some(e=>e.startsWith('Cyberpunk')))throw Error('gap mutation passed');root.children[1].x=72;
root.children[0].children[0].fills=paint('Cyberpunk','kit/select-bg');if(!check(figma).length)throw Error('ink mutation passed');
root.children[0].children[0].fills=paint('Cyberpunk','kit/chip-off-fg');pass();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: selected theme selector triggers" [] {
    let js = r#'
const fs=require('fs');const check=new Function('figma',fs.readFileSync('scripts/design/check-theme-selectors.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
const themes=['Cyberpunk · Yellow','Dodai · Light','Material 3 · Light','Neo-Brutalism · Blue','Swiss Technical · Mono'];
const families=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss Technical'];
const data={'shape/control-height':40,'shape/border-width':1,'space/sm':8,'space/xs':4,'size/icon-sm':16,'size/legend-swatch':10,'font/size/md':14,'shape/input-corner-tl':'square','shape/input-corner-tr':'square','shape/input-corner-br':'square','shape/input-corner-bl':'square'};
for(const x of ['kit/select-bg','kit/select-border','color/text','color/text-muted','color/background','color/primary','color/secondary','color/accent'])data[x]={a:1};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=cols.flatMap(c=>Object.entries(data).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
function trigger(s,name,caption){const swatches=['background','primary','secondary','accent'].map((role,i)=>({name:'Swatch',type:'FRAME',width:12,height:12,x:i*14,children:[],fills:paint(s,'color/'+role)}));
const label={name:'Selected label',type:'TEXT',characters:caption,x:9,y:9,height:22,fontSize:14,lineHeight:{unit:'PERCENT',value:161.8034},fills:paint(s,'color/text')};
const icon={name:'Chevron',width:16,height:16,x:275,y:12,fills:paint(s,'color/text-muted'),children:[]};
const row={name:'Swatches',x:213,y:14,width:54,height:12,itemSpacing:2,children:swatches};
return {name,type:'FRAME',width:300,height:40,cornerRadius:0,strokeWeight:1,strokeAlign:'INSIDE',fills:paint(s,'kit/select-bg'),strokes:paint(s,'kit/select-border'),children:[label,icon,row]};}
const pages=systems.map((s,i)=>({name:s+' / Components',children:[trigger(s,'ThemeSelector',themes[i]),trigger(s,'DesignSystemSelector',families[i])]}));
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
function pass(){const e=check(figma);if(e.length)throw Error('valid '+JSON.stringify(e))}pass();
const a=pages[0].children[0].children[2];a.itemSpacing=3;if(!check(figma).some(e=>e.startsWith('Cyberpunk: ThemeSelector')))throw Error('gap mutation passed');a.itemSpacing=2;
const b=pages[1].children[1].children[0];b.fills=paint('Dodai','color/text-muted');if(!check(figma).some(e=>e.startsWith('Dodai: DesignSystemSelector')))throw Error('paint mutation passed');b.fills=paint('Dodai','color/text');
const c=pages[2].children[0].children[2].children[3];c.x=44;if(!check(figma).some(e=>e.startsWith('Material: ThemeSelector')))throw Error('position mutation passed');c.x=42;pass();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: tap tempo initial static subset" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-carousel-dialog-tap.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
// Independently selected token inputs and derived expected dimensions.
const data={'space/md':16,'space/sm':8,'font/size/xxl':24,'font/size/md':14,'font/size/sm':12,'shape/control-height':40,'color/text':0,'color/text-muted':0};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=cols.flatMap(c=>Object.entries(data).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const text=(s,chars,size,ink,name)=>({name,type:'TEXT',characters:chars,fontSize:size,fills:paint(s,ink)});
const controls=(name,labels)=>({name,layoutMode:'HORIZONTAL',itemSpacing:8,children:labels.map(x=>({name:'Tempo control',height:x==='Tap'?56:40,width:x==='Tap'?120:50,children:[{characters:x}]}))});
const page=s=>({name:s+' / Components',children:[{name:'TapTempo',type:'FRAME',layoutMode:'VERTICAL',itemSpacing:16,fills:[],children:[{name:'Tempo readout',layoutMode:'HORIZONTAL',itemSpacing:8,children:[text(s,'—',43.2,'color/text','Tempo value'),{name:'Tempo unit',paddingBottom:8,children:[text(s,'BPM',14,'color/text-muted')]}]},text(s,'Tap along with the beat',12,'color/text-muted','Tempo note'),{name:'Tempo lights',layoutMode:'HORIZONTAL',itemSpacing:8,children:Array.from({length:4},()=>({type:'ELLIPSE',width:22,height:22}))},controls('Tempo main controls',['−1','Tap','+1']),controls('Tempo secondary controls',['Play','Reset'])]}]});
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:systems.map(page)}};
const run=()=>check(figma); if(run().length)throw Error('valid '+JSON.stringify(run()));
const light=figma.root.children[0].children[0].children[2].children[0];light.width=21;if(!run().some(x=>x.startsWith('Cyberpunk')))throw Error('light mutation');light.width=22;
const value=figma.root.children[1].children[0].children[0].children[0];value.fills=paint('Dodai','color/text-muted');if(!run().some(x=>x.startsWith('Dodai')))throw Error('paint mutation');value.fills=paint('Dodai','color/text');
const tap=figma.root.children[2].children[0].children[3].children[1];tap.height=55;if(!run().some(x=>x.startsWith('Material')))throw Error('tap mutation');tap.height=56;
if(run().length)throw Error('restore');
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: default composed calendar panels" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-composed-calendars.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const data={'space/sm':8,'space/md':16,'space/xs':4,'shape/control-height':40,'font/size/sm':12,'color/text-muted':0,'button/ghost-idle-fg':0};
const vars=cols.flatMap(c=>Object.entries({...data,'look/tonal':c.id==='Material'}).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const caption=(s,t)=>({name:'Composite caption',type:'TEXT',characters:t,fontSize:12,fills:paint(s,'color/text-muted')});
function date(s){const day={name:'Date day 12',width:32,children:[{type:'TEXT',characters:'12',fills:paint(s,'button/ghost-idle-fg')}]};const weeks=Array.from({length:6},(_,i)=>({name:`Date week ${i+1}`,children:Array.from({length:7},(_,j)=>i===2&&j===3?day:{})}));return {name:'Composite date',children:[{name:'Date grid',children:weeks}]}}
function time(s){let inner;if(s==='Material'){inner=[{name:'Time readouts',children:Array.from({length:2},()=>({type:'FRAME',name:'Time 00',width:96,height:80,children:[{characters:'00'}]}))},{name:'Time dial',width:256}]}else{inner=[{name:'Time steppers',itemSpacing:8,children:Array.from({length:2},()=>({type:'FRAME',children:[{name:'Time 00',width:64,height:56,children:[{characters:'00'}]}]}))}]};return {name:'Composite time',layoutMode:'VERTICAL',children:inner}}
function panel(name,children){return {name,type:'FRAME',layoutMode:'VERTICAL',itemSpacing:8,paddingLeft:8,paddingRight:8,paddingTop:8,paddingBottom:8,children}}
function page(s){const times={name:'Range times',layoutMode:'HORIZONTAL',itemSpacing:16,children:['Start','End'].map(x=>({name:x+' time',layoutMode:'VERTICAL',itemSpacing:4,children:[caption(s,x),time(s)]}))};return {name:s+' / Components',children:[panel('DateTimePicker',[date(s),time(s),caption(s,'00:00')]),panel('DateTimeRangePicker',[date(s),times,caption(s,'pick the start day, then the end day')])]}}
const pages=systems.map(page),figma={root:{children:pages},variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars}};
const valid=()=>{const e=check(figma);if(e.length)throw Error('valid '+JSON.stringify(e))};
const reject=(s,n)=>{if(!check(figma).some(e=>e.startsWith(s+': '+n)))throw Error('mutation accepted '+s+' '+n)};
valid();
const p=pages[0].children[0];p.paddingLeft=9;reject('Cyberpunk','DateTimePicker');p.paddingLeft=8;
const d=pages[1].children[1].children[0].children[0].children[2].children[3].children[0];d.fills=paint('Dodai','color/text-muted');reject('Dodai','DateTimeRangePicker');d.fills=paint('Dodai','button/ghost-idle-fg');
const a=pages[2].children[1].children[1].children[1].children[1].children[0].children[0];a.width=95;reject('Material','DateTimeRangePicker');a.width=96;
const r=pages[3].children[1].children[1];r.itemSpacing=15;reject('Neobrutalism','DateTimeRangePicker');r.itemSpacing=16;
const c=pages[4].children[0].children[2];c.characters='01:00';reject('Swiss','DateTimePicker');c.characters='00:00';valid();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: carousel static viewport and pages" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-carousel-static.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
// Hand-calculated reference dimensions, not generated from the fixture builder.
const data={Cyberpunk:{gap:16,sm:8,xs:4,d:6,side:48,vw:512,w:624,rh:120},Dodai:{gap:16,sm:12,xs:8,d:6,side:48,vw:512,w:632,rh:120},Material:{gap:8,sm:8,xs:4,d:4,side:40,vw:496,w:592,rh:120},Neobrutalism:{gap:20,sm:10,xs:4,d:8,side:40,vw:520,w:620,rh:120},Swiss:{gap:16,sm:8,xs:4,d:4,side:40,vw:512,w:608,rh:120}};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=systems.flatMap(s=>{const d=data[s];return Object.entries({'look/tonal':s==='Material','space/md':d.gap,'space/sm':d.sm,'space/xs':d.xs,'size/bar-thickness':d.d,'shape/control-height':d.side,'color/primary':{a:1},'color/border-strong':{a:1}}).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}))});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const pages=systems.map(s=>{const {gap,sm,xs,d,side,vw,w,rh}=data[s];
  const slots=[0,1,2].map(i=>({name:`Carousel slot ${i+1}`,type:'FRAME',width:160,height:120,x:i*(160+gap),y:0}));
  const view={name:'Carousel viewport',type:'FRAME',layoutMode:'HORIZONTAL',width:vw,height:120,x:side+sm,y:0,itemSpacing:gap,clipsContent:true,children:slots};
  const row={name:'Carousel row',type:'FRAME',layoutMode:'NONE',width:w,height:rh,x:0,y:0,children:[{name:'Previous arrow placeholder'},view,{name:'Next arrow placeholder'}]};
  const active={name:'Active page',type:'RECTANGLE',x:0,width:3*d,height:d,fills:paint(s,'color/primary')};
  const other={name:'Other page',type:'RECTANGLE',x:3*d+xs,width:d,height:d,fills:paint(s,'color/border-strong')};
  const dots={name:'Carousel indicators',layoutMode:'HORIZONTAL',width:4*d+xs,height:d,x:(w-4*d-xs)/2,y:rh+sm,itemSpacing:xs,children:[active,other]};
  return {name:s+' / Components',children:[{name:'Carousel',type:'FRAME',layoutMode:'NONE',width:w,height:rh+sm+d,children:[row,dots]}]};
});
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
function pass(){const e=check(figma);if(e.length)throw Error('valid rejected '+JSON.stringify(e))}
function fail(s){if(!check(figma).some(e=>e.startsWith(s+': Carousel')))throw Error('mutation accepted '+s)}
pass();
const slot=pages[0].children[0].children[0].children[1].children[1];slot.x++;fail('Cyberpunk');slot.x--;
const dot=pages[2].children[0].children[1].children[0];dot.fills=paint('Material','color/border-strong');fail('Material');dot.fills=paint('Material','color/primary');
const track=pages[4].children[0].children[0].children[1];track.width++;fail('Swiss');track.width--;
pass();console.log('Carousel mock: valid, mutations rejected, restored pass');
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: failed image and plain markdown geometry" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-image-markdown-static.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const data={'space/md':16,'space/sm':8,'space/xs':4,'font/size/md':15,'color/surface-raised':{a:1},'color/border':{a:1},'color/text-muted':{a:1},'color/text':{a:1},'color/primary':{a:1}};
const vars=cols.flatMap(c=>Object.entries(data).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const txt=(s,name,characters,ink,w=80,h=24)=>({name,type:'TEXT',characters,fontSize:15,width:w,height:h,fills:paint(s,ink)});
const page=s=>{
 const fallback=txt(s,'Image fallback','image unavailable','color/text-muted',120,24); fallback.x=60; fallback.y=63;
 const img={name:'Image',type:'FRAME',width:240,height:150,clipsContent:true,fills:paint(s,'color/surface-raised'),strokes:paint(s,'color/border'),children:[fallback]};
 const paragraph=txt(s,'Markdown paragraph','Body text.','color/text');
 const rows=['First item','Nested item'].map((value,i)=>({name:'Markdown item',paddingLeft:i*18,itemSpacing:8,children:[{name:'List marker',width:22,children:[txt(s,'mark',i?'◦':'•','color/primary',8)]},txt(s,'List body',value,'color/text')]}));
 return {name:s+' / Components',children:[img,{name:'Markdown',type:'FRAME',width:320,itemSpacing:16,children:[paragraph,{name:'Markdown list',itemSpacing:4,children:rows}]}]};
};
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:systems.map(page)}};
const pass=()=>{const out=check(figma); if(out.length)throw Error(JSON.stringify(out));};
const fail=(s,n)=>{if(!check(figma).some(e=>e.startsWith(s+': '+n)))throw Error('mutation accepted');};
pass();
const img=figma.root.children[0].children[0]; img.width=241; fail('Cyberpunk','Image'); img.width=240;
const row=figma.root.children[2].children[1].children[1].children[1];row.paddingLeft=17;fail('Material','Markdown');row.paddingLeft=18;
const mark=row.children[0].children[0];mark.fills=paint('Material','color/text');fail('Material','Markdown');mark.fills=paint('Material','color/primary');
pass();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: menu bar and select option idle previews" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-menubar-selectoption.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
const data={'shape/control-height':40,'size/menu-row-min-height':40,'space/xs':4,'space/sm':8,'space/md':16,'font/size/md':14,'font/label-case':'normal','button/ghost-idle-bg':{},'button/ghost-idle-fg':{},'kit/row-off-bg':{},'kit/row-off-fg':{}};
const cols=systems.map(name=>({name,id:name,defaultModeId:'base'}));
const vars=cols.flatMap(c=>Object.entries(data).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const pages=systems.map(s=>{
 let x=0;
 const headers=['File','Edit','View','Window','Help'].map((name,i)=>{
  const width=[72,72,72,88,72][i], n={name:'Menu trigger',width,height:40,x,paddingLeft:20,paddingRight:20,fills:paint(s,'button/ghost-idle-bg'),children:[{name:'Menu title',characters:name,fontSize:14,textCase:'ORIGINAL',x:20,fills:paint(s,'button/ghost-idle-fg')}]};x+=width+4;return n;
 });
 const rows=['Beta','Gamma'].map((name,i)=>({name:'Idle option preview',width:200,height:40,y:i*42,paddingLeft:16,paddingRight:16,paddingTop:2,paddingBottom:2,itemSpacing:8,fills:paint(s,'kit/row-off-bg'),children:[{name:'Option label',height:20,characters:name,fontSize:14,x:16,fills:paint(s,'kit/row-off-fg')}]}));
 return {name:s+' / Components',children:[{name:'MenuBar',type:'FRAME',layoutMode:'HORIZONTAL',itemSpacing:4,children:headers},{name:'SelectOption',type:'FRAME',layoutMode:'VERTICAL',width:200,itemSpacing:2,children:rows}]};
});
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
function ok(){const e=check(figma);if(e.length)throw Error('valid '+JSON.stringify(e));} ok();
const menu=pages[0].children[0].children[0];menu.height=39;if(!check(figma).some(e=>e.startsWith('Cyberpunk: MenuBar')))throw Error('menu mutation');menu.height=40;
const label=pages[1].children[1].children[0].children[0];label.fills=paint('Dodai','button/ghost-idle-fg');if(!check(figma).some(e=>e.startsWith('Dodai: SelectOption')))throw Error('option mutation');label.fills=paint('Dodai','kit/row-off-fg');
const row=pages[2].children[1].children[1];row.y++;if(!check(figma).some(e=>e.startsWith('Material: SelectOption')))throw Error('position mutation');row.y--;ok();
const min=vars.find(v=>v.id==='Swisssize/menu-row-min-height'), rows=pages[4].children[1].children;
min.valuesByMode.base=60;if(!check(figma).some(e=>e.startsWith('Swiss: SelectOption')))throw Error('minimum mutation');rows.forEach((r,i)=>{r.height=60;r.y=i*62});ok();
min.valuesByMode.base=10;rows.forEach((r,i)=>{r.height=24;r.y=i*26});ok();
rows[0].height=10;if(!check(figma).some(e=>e.startsWith('Swiss: SelectOption')))throw Error('content overflow mutation');rows[0].height=24;
min.valuesByMode.base=40;rows.forEach((r,i)=>{r.height=40;r.y=i*42});ok();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: static sheet layout anchors" [] {
    let js = r#'
const fs=require('fs');const check=new Function('figma',fs.readFileSync('scripts/design/check-sheet-layout.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
const vals={'space/lg':24,'space/md':16,'shape/control-height':40,'size/sheet-handle-w':32,'size/sheet-handle-h':4,'font/size/lg':18,'look/tonal':false,'color/text':{},'color/on-surface-variant':{},'color/border-strong':{}};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=cols.flatMap(c=>Object.entries({...vals,'look/tonal':c.name==='Material'}).map(([name,value])=>({name,id:c.name+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const panel=(s,kind)=>{const bottom=kind==='bottom',full=kind==='full',w=bottom||full?640:320;
  const title={name:'Sheet title',type:'TEXT',width:100,height:30,fontSize:18,fills:paint(s,'color/text'),x:bottom?270:full?80:24,y:bottom?44:29};
  const body={name:'Sheet body placeholder',x:24,y:bottom?90:full?88:80,width:w-48};
  const item=bottom?{name:'Sheet handle',x:304,y:24,width:32,height:4,fills:paint(s,s==='Material'?'color/on-surface-variant':'color/border-strong')}:{name:'Close placeholder',x:full?24:256,y:24,width:40,height:40};
  return {name:'Sheet panel',layoutMode:'NONE',width:w,height:bottom?280:480,x:kind==='side'?320:0,y:bottom?200:0,fills:[],strokes:[],children:[item,title,body]};};
const pages=systems.map(s=>({name:s+' / Components',children:[['SideSheet','side'],['BottomSheet','bottom'],['FullScreenDialog','full']].map(([name,kind])=>({name,type:'FRAME',layoutMode:'NONE',width:640,height:480,fills:[],children:[panel(s,kind)]}))}));
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const verify=()=>{const out=check(figma);if(out.length)throw Error('valid '+JSON.stringify(out))};
verify();let p=pages[0].children[0].children[0];p.x=319;if(!check(figma).some(e=>e.includes('SideSheet')))throw Error('side mutation');p.x=320;
p=pages[2].children[1].children[0].children[0];p.fills=paint('Material','color/text');if(!check(figma).some(e=>e.includes('BottomSheet')))throw Error('handle mutation');p.fills=paint('Material','color/on-surface-variant');
p=pages[4].children[2].children[0].children[2];p.y=89;if(!check(figma).some(e=>e.includes('FullScreenDialog')))throw Error('full mutation');p.y=88;verify();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: appbar static layout contracts" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-appbar-layout.js','utf8'));
// Independently transcribed token values and positions for five default modes.
const data={Cyberpunk:{sm:8,md:16,xs:4,upper:true},Dodai:{sm:12,md:16,xs:8,upper:false},Material:{sm:8,md:16,xs:4,upper:false},Neobrutalism:{sm:8,md:16,xs:4,upper:false},Swiss:{sm:8,md:16,xs:4,upper:true}};
const cols=Object.keys(data).map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=cols.flatMap(c=>{const d=data[c.id];return Object.entries({'space/sm':d.sm,'space/md':d.md,'space/xs':d.xs,'size/touch-target':48,'font/label-case':d.upper?'uppercase':'none'}).map(([name,value])=>({name,variableCollectionId:c.id,valuesByMode:{base:value}}))});
function page(s){const d=data[s],pad=d.sm+4;
 const lead={name:'App bar leading',x:pad,width:48};
 const title={type:'TEXT',name:'App bar title',characters:'Title',textCase:d.upper?'UPPER':'ORIGINAL',x:pad+48+d.sm};
 const acts={name:'App bar actions',x:360-pad-(48+d.xs),width:48+d.xs,itemSpacing:d.xs,children:[{x:0,width:24},{x:24+d.xs,width:24}]};
 const items={name:'App bar items',x:16,width:72+2*d.xs,itemSpacing:d.xs,children:[{x:0,width:24},{x:24+d.xs,width:24},{x:48+2*d.xs,width:24}]};
 const trail={name:'App bar trailing',x:304,width:40};
 return {name:s+' / Components',children:[{type:'FRAME',name:'TopAppBar',width:360,children:[lead,title,acts]},{type:'FRAME',name:'BottomAppBar',width:360,children:[items,trail]}]};}
const pages=cols.map(c=>page(c.name));const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const valid=()=>{const r=check(figma);if(r.length)throw Error('expected pass '+JSON.stringify(r))};
const fail=(s,name)=>{if(!check(figma).some(e=>e.startsWith(s+': '+name)))throw Error('mutation accepted')};
valid();let t=pages[0].children[0].children[0];t.x++;fail('Cyberpunk','TopAppBar');t.x--;
t=pages[1].children[0].children[2];t.itemSpacing++;fail('Dodai','TopAppBar');t.itemSpacing--;
t=pages[2].children[1].children[0];t.children[1].x++;fail('Material','BottomAppBar');t.children[1].x--;
t=pages[3].children[1].children[1];t.x++;fail('Neobrutalism','BottomAppBar');t.x--;
t=pages[4].children[0].children[1];t.textCase='ORIGINAL';fail('Swiss','TopAppBar');t.textCase='UPPER';valid();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: split button and expanded fab menu static subsets" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-split-fab-menu.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
// Independently specified common values; Material uses the tonal branch.
const data={'shape/control-height':40,'look/tonal':false,'space/sm':8,'space/md':16,'space/lg':24,'font/size/md':14,'font/label-case':'normal','size/icon-sm':16,'button/primary-idle-bg':{},'button/primary-idle-fg':{},'kit/fab-bg':{},'kit/fab-fg':{}};
const cols=systems.map(name=>({name,id:name,defaultModeId:'base'}));
const vars=cols.flatMap(c=>Object.entries({...data,'look/tonal':c.name==='Material'}).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const pages=systems.map(s=>{
 const tonal=s==='Material',side=tonal?56:48,sz=tonal?24:20.16,gap=tonal?2:4;
 const label={name:'Split label',characters:'Save',fontSize:14,textCase:'ORIGINAL',fills:paint(s,'button/primary-idle-fg')};
 const lead={name:'Split lead',x:0,width:72,height:40,fills:paint(s,'button/primary-idle-bg'),children:[label]};
 const arrow={name:'Split arrow',width:16,height:16,x:16,fills:paint(s,'button/primary-idle-fg')};
 const toggle={name:'Split toggle',x:72+gap,width:48,height:40,paddingLeft:0,paddingRight:0,fills:paint(s,'button/primary-idle-bg'),children:[arrow]};
 const action=(name,width,i)=>({name:'Menu action',width,height:side,x:160-width,y:i*(side+10),paddingLeft:16,paddingRight:24,itemSpacing:8,children:[{name:'Action icon',width:sz,height:sz,x:16},{name:'Action label',characters:name,fontSize:14,textCase:'ORIGINAL',x:24+sz}]});
 const close={name:'Menu close icon',width:sz,height:sz,x:(side-sz)/2,fills:paint(s,'kit/fab-fg')};
 const main={name:'Menu main',width:side,height:side,x:160-side,y:2*(side+10),fills:paint(s,'kit/fab-bg'),children:[close]};
 return {name:s+' / Components',children:[{name:'SplitButton',type:'FRAME',layoutMode:'HORIZONTAL',itemSpacing:gap,children:[lead,toggle]},{name:'FabMenu',type:'FRAME',layoutMode:'VERTICAL',width:160,itemSpacing:10,children:[action('Photo',160,0),action('File',145,1),main]}]};
});
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
function pass(){const e=check(figma);if(e.length)throw Error('valid '+JSON.stringify(e));} pass();
const toggle=pages[0].children[0].children[1];toggle.width=47;if(!check(figma).some(e=>e.startsWith('Cyberpunk: SplitButton')))throw Error('split width mutation');toggle.width=48;
const main=pages[1].children[1].children[2];main.fills=paint('Dodai','button/primary-idle-bg');if(!check(figma).some(e=>e.startsWith('Dodai: FabMenu')))throw Error('fab paint mutation');main.fills=paint('Dodai','kit/fab-bg');
const row=pages[2].children[1].children[1];row.y++;if(!check(figma).some(e=>e.startsWith('Material: FabMenu')))throw Error('fab layout mutation');row.y--;pass();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: tabs and theme switcher bar static layout" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-tabs-theme-bar-layout.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
const cols=systems.map(name=>({name,id:name,defaultModeId:'base'}));
const data={'look/segmented-tabs':false,'look/tonal':false,'shape/control-height':40,'space/md':16,'space/sm':8,'space/xs':4,'font/size/md':15,'font/label-case':'normal','button/primary-idle-bg':0,'button/primary-idle-fg':0,'button/outline-idle-bg':0,'button/outline-idle-fg':0};
const vars=cols.flatMap(c=>Object.entries({...data,'look/segmented-tabs':c.id==='Dodai','look/tonal':c.id==='Material','font/label-case':c.id==='Cyberpunk'?'uppercase':'normal'}).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const label=(s,name,txt,ink)=>({name,type:'TEXT',characters:txt,fontSize:s==='Material'&&name==='Tab label'?14:15,textCase:s==='Cyberpunk'?'UPPER':'ORIGINAL',lineHeight:s==='Material'&&name==='Tab label'?{unit:'PIXELS',value:20}:null,fills:paint(s,ink)});
const tab=(s,name,labels)=>{let row={name,type:'FRAME',layoutMode:'HORIZONTAL',itemSpacing:4,children:labels.map((v,i)=>({name:'Tab slot',layoutMode:'HORIZONTAL',width:120,height:s==='Dodai'?34:40,paddingLeft:16,paddingRight:16,x:i*124,children:[label(s,'Tab label',v,'color/text')]}))};if(s!=='Dodai')return row; row.name='Tab row';return {name,type:'FRAME',layoutMode:'HORIZONTAL',paddingLeft:2,paddingRight:2,paddingTop:2,paddingBottom:2,children:[row]}};
const bar=s=>({name:'ThemeSwitcherBar',type:'FRAME',layoutMode:'HORIZONTAL',itemSpacing:8,children:['Theme A','Theme B','Theme C'].map((v,i)=>{const k=i===0?'primary':'outline';return {name:'Theme button',height:40,width:100,x:i*108,fills:paint(s,`button/${k}-idle-bg`),children:[label(s,'Theme label',v,`button/${k}-idle-fg`)]}})});
const pages=systems.map(s=>({name:s+' / Components',children:[tab(s,'TabItem',['Home']),tab(s,'Tabs',['One','Two','Three']),bar(s)]}));
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const verify=()=>{let e=check(figma);if(e.length)throw Error('valid '+JSON.stringify(e))};const fail=(s,n)=>{if(!check(figma).some(e=>e.startsWith(s)&&e.includes(n)))throw Error('mutation missed '+s+n)};
verify();let n=pages[0].children[0].children[0];n.height=39;fail('Cyberpunk','TabItem');n.height=40;
n=pages[1].children[1].children[0];n.itemSpacing=9;fail('Dodai','Tabs');n.itemSpacing=4;
n=pages[2].children[2].children[1].children[0];n.fills=paint('Material','button/primary-idle-fg');fail('Material','ThemeSwitcherBar');n.fills=paint('Material','button/outline-idle-fg');verify();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: adaptive shell and snap settled geometry" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-adaptive-shell-snap.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
// Hand-transcribed example dimensions; varying token values exercise independent geometry.
const data={Cyberpunk:{gap:4,thick:6},Dodai:{gap:8,thick:6},Material:{gap:4,thick:6},Neobrutalism:{gap:4,thick:6},Swiss:{gap:4,thick:6}};
const collections=systems.map(name=>({name,id:name,defaultModeId:'base'}));
const vars=systems.flatMap(s=>Object.entries({'space/xs':data[s].gap,'size/bar-thickness':data[s].thick,'color/text':{a:1}}).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}})));
const paint=s=>[{boundVariables:{color:{id:s+'color/text'}}}];
const pages=systems.map(s=>{
  const {gap}=data[s];
  const shell={name:'ResponsiveShell',type:'FRAME',width:800,height:240,children:[{name:'Shell sidebar',x:0,y:0,width:220,height:240},{name:'Shell content',x:220,y:0,width:580,height:240}]};
  const markers=[{name:'Snap indicator',x:0,y:0,width:4.5,height:13.5,cornerRadius:4.5,opacity:0.7,fills:paint(s)},{name:'Snap indicator',x:0,y:13.5+gap,width:4.5,height:4.5,cornerRadius:4.5,opacity:0.25,fills:paint(s)}];
  const stack={name:'SnapStack',type:'FRAME',width:240,height:200,clipsContent:false,children:[{name:'Snap page',x:0,y:0,width:240,height:200},{name:'Snap indicators',x:240+gap,y:(200-18-gap)/2,width:4.5,height:18+gap,children:markers}]};
  return {name:s+' / Components',children:[shell,stack]};
});
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:pages}};
const valid=()=>{const errors=check(figma);if(errors.length)throw Error('valid '+JSON.stringify(errors))};
const reject=(s,n)=>{if(!check(figma).some(e=>e.startsWith(s+': '+n)))throw Error('mutation accepted '+n)};
valid();
const content=pages[0].children[0].children[1];content.x=219;reject('Cyberpunk','ResponsiveShell');content.x=220;
const dot=pages[1].children[1].children[1].children[0];dot.opacity=0.25;reject('Dodai','SnapStack');dot.opacity=0.7;
const indicators=pages[2].children[1].children[1];indicators.x++;reject('Material','SnapStack');indicators.x--;
valid();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: selection track fill example" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-selection-track.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=systems.flatMap(s=>['color/primary','color/text'].map(n=>({name:n,id:s+n,variableCollectionId:s,valuesByMode:{base:{a:1}}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const marker=(s,name,x)=>({name,type:'FRAME',width:80,height:40,x,y:0,cornerRadius:0,strokes:[],fills:paint(s,'color/primary'),children:[]});
const slot=(i)=>({name:`Track item ${i+1}`,type:'FRAME',width:80,height:40,x:80*i,y:0,fills:[],children:[]});
const page=s=>({name:s+' / Components',children:[{name:'SelectionTrack/Marker',type:'FRAME',width:240,height:40,layoutMode:'NONE',fills:[],children:[marker(s,'Track fill marker',80),slot(0),slot(1),slot(2)]},{name:'SelectionMarker',type:'FRAME',width:80,height:40,layoutMode:'NONE',fills:[],children:[marker(s,'Fill marker preview',0)]}]});
const pages=systems.map(page),figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const valid=()=>{const out=check(figma);if(out.length)throw Error('valid '+JSON.stringify(out))};
const fail=(i,name)=>{if(!check(figma).some(e=>e.startsWith(systems[i]+': '+name)))throw Error('missed '+name)};
valid();
const track=pages[0].children[0].children[0];track.x=81;fail(0,'SelectionTrack/Marker');track.x=80;
const slot2=pages[1].children[0].children[2];slot2.width=79;fail(1,'SelectionTrack/Marker');slot2.width=80;
const mark=pages[2].children[1].children[0];mark.fills=paint('Material','color/text');fail(2,'SelectionMarker');mark.fills=paint('Material','color/primary');
valid();console.log('selection track mutation and restore passed');
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: tree and event previews" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-tree-event-previews.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
// Independent example contract: control 40, icon 16, sm 8, xs 4, md 16.
const data={'shape/control-height':40,'size/icon-sm':16,'space/sm':8,'space/xs':4,'space/md':16,'font/size/md':14,'font/label-case':'normal','shape/chamfer':0,'shape/chamfered-corners':'0000','kit/row-off-bg':0,'color/text':0,'color/info':0,'color/background':0};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=cols.flatMap(c=>Object.entries(data).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
function text(s,label,x,y){return {name:'Preview tree label',type:'TEXT',characters:label,x,y,height:20,fontSize:14,fills:paint(s,'color/text'),textCase:'ORIGINAL',lineHeight:{unit:'PERCENT',value:(1+Math.sqrt(5))*50}};}
function tree(s,name,entries){return {name,type:'FRAME',layoutMode:'VERTICAL',width:220,itemSpacing:0,children:entries.map(([v,d,e],i)=>({name:'Preview tree row',width:220,height:32,x:0,y:i*32,fills:paint(s,'kit/row-off-bg'),children:[{name:'Preview chevron slot',width:16,height:16,x:8+16*d,y:8,children:e?[{}]:[]},text(s,v,28+16*d,6)]}))};}
function event(s){const t=text(s,'Shipped',28,0);t.name='Preview event title';return {name:'TimelineEvent',type:'FRAME',height:36,itemSpacing:0,children:[{name:'Preview event body',x:0,y:0,paddingLeft:28,paddingBottom:16,height:36,children:[t]},{name:'Preview event marker',x:0,y:0,width:12,height:12,fills:paint(s,'color/info')},{name:'Preview event rail',x:5,y:12,width:2,height:24,fills:paint(s,'color/background')}]};}
const pages=systems.map(s=>({name:s+' / Components',children:[tree(s,'TreeItem / TreeRow',[['Folder',0,true],['file.txt',1,false]]),tree(s,'TreeNavigation',[['Designs',0,true],['Dodai',1,false],['Material',1,false],['Settings',0,true]]),event(s)]}));
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
function ok(){let x=check(figma);if(x.length)throw Error('valid '+JSON.stringify(x));}function fail(s,n){if(!check(figma).some(x=>x.startsWith(s+': '+n)))throw Error('mutation accepted '+n)}
ok();let n=pages[0].children[0].children[1].children[0];n.x++;fail('Cyberpunk','TreeItem / TreeRow');n.x--;
n=pages[1].children[1].children[1];const p=n.fills;n.fills=paint('Dodai','color/info');fail('Dodai','TreeNavigation');n.fills=p;
n=pages[2].children[2].children[2];n.width++;fail('Material','TimelineEvent');n.width--;ok();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: settled count and stopped loading outline" [] {
    let js = r#'
const fs = require('fs');
const check = new Function('figma', fs.readFileSync('scripts/design/check-stat-loading-previews.js', 'utf8'));
const systems = ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss'];
// Hand-entered default sizes; each collection has distinct token identities.
const data = {Cyberpunk: [18, 48], Dodai: [18, 48], Material: [18, 48], Neobrutalism: [20, 48], Swiss: [19, 48]};
const cols = systems.map(s => ({name:s, id:s, defaultModeId:'base'}));
const vars = cols.flatMap(c => Object.entries({'font/size/lg':data[c.id][0], 'size/touch-target':data[c.id][1], 'color/text':{}, 'color/primary':{}}).map(([name,value]) => ({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint = (s,n) => [{boundVariables:{color:{id:s+n}}}];
// Phase zero has twelve symmetric lobes. This independently generates the 72 coordinates.
const extent = 18.654545454545456;
const side = 2 * extent;
const points = Array.from({length:72}, (_,i) => {const a = Math.PI*i/36, r=(19/1.1)*(1+0.08*Math.cos(12*a)); return `${i?'L':'M'} ${extent+r*Math.cos(a)} ${extent+r*Math.sin(a)}`}).join(' ')+' Z';
const pages = systems.map(s => ({name:s+' / Components',children:[
  {name:'Stat (CountUp)',type:'FRAME',children:[{name:'CountUp value',type:'TEXT',characters:'12.5k',fontSize:data[s][0],fills:paint(s,'color/text')}]},
  {name:'LoadingIndicator',type:'FRAME',width:data[s][1],height:data[s][1],fills:[],children:[{name:'Loading phase 0',type:'VECTOR',width:side,height:side,x:(data[s][1]-side)/2,y:(data[s][1]-side)/2,fills:paint(s,'color/primary'),strokes:[],vectorPaths:[{data:points}]}]}
]}));
const figma = {variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const ok = () => { const out = check(figma); if(out.length) throw Error('valid '+JSON.stringify(out)); };
ok();
const value=pages[0].children[0].children[0];value.characters='12,480';if(!check(figma).some(e=>e.startsWith('Cyberpunk: CountUp')))throw Error('count mutation');value.characters='12.5k';
const shape=pages[1].children[1].children[0];const old=shape.fills;shape.fills=paint('Dodai','color/text');if(!check(figma).some(e=>e.startsWith('Dodai: LoadingIndicator')))throw Error('paint mutation');shape.fills=old;
const path=shape.vectorPaths[0].data;shape.vectorPaths[0].data='M 0 0 L 1 1 Z';if(!check(figma).some(e=>e.startsWith('Dodai: LoadingIndicator')))throw Error('path mutation');
shape.vectorPaths[0].data=path.replace(/Z\s*$/,' L 0 0 Z');if(!check(figma).some(e=>e.startsWith('Dodai: LoadingIndicator')))throw Error('wrong closing point');
shape.vectorPaths[0].data=path.replace(/Z\s*$/,' L '+(2*extent)+' '+extent+' Z');ok();shape.vectorPaths[0].data=path;
const root=pages[2].children[1];root.width=42;if(!check(figma).some(e=>e.startsWith('Material: LoadingIndicator')))throw Error('size mutation');root.width=48;
ok();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: command palette and search view static layout" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-command-search-layout.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
// Independently selected sample token values and expected dimensions, not read from build.js.
const data={'space/md':16,'space/sm':8,'shape/control-height':40,'font/size/md':14,'size/dialog-width':520,'size/icon':24};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=cols.flatMap(c=>Object.entries({...data,'look/tonal':c.id==='Material','color/text-muted':{a:1}}).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const page=s=>{const tonal=s==='Material'; return {name:s+' / Components',children:[
{name:'CommandPalette',type:'FRAME',width:520,layoutMode:'VERTICAL',paddingLeft:16,paddingRight:16,paddingTop:16,paddingBottom:16,itemSpacing:8,children:[{name:'Palette input slot',width:488,height:40},{name:'Palette empty',width:488,paddingLeft:16,paddingRight:16,paddingTop:16,paddingBottom:16,children:[{characters:'No matching commands',fontSize:14,fills:paint(s,'color/text-muted')}]}]},
{name:'SearchView',type:'FRAME',width:320,children:[{name:'Search head',width:320,height:tonal?56:40,paddingLeft:tonal?16:0,paddingRight:tonal?16:0,itemSpacing:tonal?16:8,children:[{name:'Search icon',width:tonal?24:15.4,height:tonal?24:15.4},{name:'Search input slot',width:tonal?248:296.6,height:40}]}]}
]}};
const pages=systems.map(page),figma={root:{children:pages},variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars}};
const ok=()=>{let e=check(figma);if(e.length)throw Error('valid '+JSON.stringify(e))};
const fail=(s,n)=>{if(!check(figma).some(e=>e.startsWith(s+': '+n)))throw Error('mutation missed '+s+n)};
ok();let x=pages[0].children[0];x.paddingLeft=15;fail('Cyberpunk','CommandPalette');x.paddingLeft=16;
x=pages[1].children[0].children[1].children[0];x.fills=paint('Dodai','color/text');fail('Dodai','CommandPalette');x.fills=paint('Dodai','color/text-muted');
x=pages[2].children[1].children[0];x.height=55;fail('Material','SearchView');x.height=56;
x=pages[4].children[1].children[0].children[1];x.width=295;fail('Swiss','SearchView');x.width=296.6;ok();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: analog clock and half knob static contracts" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-clock-knob-static.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
const sizes={Cyberpunk:{sm:8,xl:24},Dodai:{sm:12,xl:22},Material:{sm:8,xl:24},Neobrutalism:{sm:8,xl:26},Swiss:{sm:8,xl:26}};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=collections.flatMap(c=>Object.entries({'space/sm':sizes[c.id].sm,'font/size/xl':sizes[c.id].xl,'color/text':{},'color/primary':{},'kit/progress-track':{},'kit/progress-fill':{}}).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const make=s=>({name:s+' / Components',children:[
  {name:'Clock',type:'FRAME',layoutMode:'VERTICAL',itemSpacing:sizes[s].sm,children:[
    {name:'Clock face',type:'FRAME',width:180,height:180,children:[
      {name:'Hour hand',width:4,height:45,x:88,y:45,fills:paint(s,'color/text')},
      {name:'Minute hand',width:3,height:66.6,x:88.5,y:23.4,fills:paint(s,'color/text')},
      {name:'Second hand',width:1.5,height:90,x:89.25,y:12.6,fills:paint(s,'color/primary')}]},
    {name:'Clock readout',type:'TEXT',characters:'00:00:00',fontSize:sizes[s].xl,fills:paint(s,'color/text')}]},
  {name:'Knob',type:'FRAME',width:72,height:72,children:[
    {name:'Knob track',type:'ELLIPSE',width:70,height:70,x:1,y:1,fills:[],strokes:paint(s,'kit/progress-track'),strokeWeight:6.48,strokeAlign:'INSIDE',arcData:{startingAngle:3*Math.PI/4,endingAngle:9*Math.PI/4}},
    {name:'Knob value',type:'ELLIPSE',width:70,height:70,x:1,y:1,fills:[],strokes:paint(s,'kit/progress-fill'),strokeWeight:6.48,strokeAlign:'INSIDE',arcData:{startingAngle:3*Math.PI/4,endingAngle:3*Math.PI/2}}]}
]});
const pages=systems.map(make),figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:pages}};
const ok=()=>{const out=check(figma);if(out.length)throw Error('valid '+JSON.stringify(out))};
const fail=(s,n)=>{if(!check(figma).some(e=>e.startsWith(s+': '+n)))throw Error('mutation accepted '+s+' '+n)};
ok();
const hand=pages[0].children[0].children[0].children[1]; hand.y=24.4;fail('Cyberpunk','Clock');hand.y=23.4;
const clock=pages[1].children[0];clock.itemSpacing++;fail('Dodai','Clock');clock.itemSpacing--;
const arc=pages[2].children[1].children[1];arc.arcData.endingAngle=Math.PI;fail('Material','Knob');arc.arcData.endingAngle=3*Math.PI/2;
const track=pages[3].children[1].children[0], old=track.strokes;track.strokes=paint('Neobrutalism','kit/progress-fill');fail('Neobrutalism','Knob');track.strokes=old;
const face=pages[4].children[0].children[0];face.width=181;fail('Swiss','Clock');face.width=180;ok();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: icon default size and ink" [] {
    let js = r#'
const fs = require('fs');
const check = new Function('figma', fs.readFileSync('scripts/design/check-type-icon-previews.js','utf8'));
const systems = ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
const cols = systems.map(s => ({name:s,id:s}));
const vars = systems.map(s => ({name:'color/text',id:s+'-text',variableCollectionId:s}));
const paint = s => ({boundVariables:{color:{id:s+'-text'}}});
const pages = systems.map(s => ({name:s+' / Components',children:[{name:'Icon',type:'FRAME',layoutMode:'HORIZONTAL',itemSpacing:12,children:[0,1,2].map((_,i)=>({width:16,height:16,x:i*28,children:[{fills:[paint(s)],strokes:[]}]}))}]}));
const figma = {variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const ok = () => { const out = check(figma); if(out.length) throw Error('valid '+JSON.stringify(out)); };
const fail = system => { if(!check(figma).some(e=>e.startsWith(system+': Icon'))) throw Error('mutation accepted '+system); };
ok();
const a=pages[0].children[0].children[0]; a.width=26; fail('Cyberpunk'); a.width=16;
const b=pages[1].children[0].children[1].children[0]; b.fills=[paint('Swiss')]; fail('Dodai'); b.fills=[paint('Dodai')];
const c=pages[2].children[0].children[2]; c.x++; fail('Material'); c.x--;
const d=pages[3].children[0].children[0].children[0]; d.fills=[]; fail('Neobrutalism'); d.fills=[paint('Neobrutalism')];
ok();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: input box and progress bar rest contracts" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-compact-aliases.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const values={'shape/control-height':40,'shape/border-width':1,'shape/input-corner-tl':'square:0','shape/input-corner-tr':'square:0','shape/input-corner-br':'square:0','shape/input-corner-bl':'square:0','font/size/md':14,'space/sm':8,'look/tonal':false,'size/bar-thickness':6,'shape/chamfer':0,'shape/chamfered-corners':'0000','shape/radius':0,'look/progress-segments':0,'kit/select-bg':{a:1},'kit/select-border':{a:1},'kit/select-fg':{a:1},'kit/progress-track':{a:1},'kit/progress-fill':{a:1},'kit/progress-border':{a:1}};
const vars=cols.flatMap(c=>Object.entries({...values,'look/tonal':c.id==='Material'}).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const box=(s,name,w,h,bg,edge)=>({name,type:'FRAME',width:w,height:h,x:0,y:0,cornerRadius:0,children:[],fills:paint(s,bg),strokes:edge?paint(s,edge):[],strokeWeight:1,strokeAlign:'INSIDE'});
const pages=systems.map(s=>{
 const input=box(s,'InputBox',260,40,'kit/select-bg','kit/select-border');
 input.children.push({name:'InputBox child',type:'TEXT',characters:'120.00',fontSize:14,height:20,x:9,y:10,fills:paint(s,'kit/select-fg')});
 let root={name:'ProgressBar',type:'FRAME',width:220,height:s==='Material'?4:6,children:[],fills:[]};
 if(s==='Material'){
  const rect=(name,type,x,w,ink)=>({name,type,x,y:0,width:w,height:4,cornerRadius:type==='RECTANGLE'?2:undefined,fills:paint(s,ink),strokes:[]});
  root.children=[rect('Fill','RECTANGLE',0,140,'kit/progress-fill'),rect('Track','RECTANGLE',144,76,'kit/progress-track'),rect('Stop','ELLIPSE',216,4,'kit/progress-fill')];
 }else root.children=[box(s,'Track',220,6,'kit/progress-track','kit/progress-border'),box(s,'Fill',140,6,'kit/progress-fill')];
 return {name:s+' / Components',children:[input,root]};
});
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const ok=()=>{const errors=check(figma);if(errors.length)throw Error('valid '+JSON.stringify(errors))};
const fail=(s,n)=>{if(!check(figma).some(e=>e.startsWith(s+': '+n)))throw Error('mutation accepted '+s+' '+n)};
ok();
const input=pages[0].children[0].children[0];input.x++;fail('Cyberpunk','InputBox');input.x--;
const fill=pages[1].children[1].children[1];const old=fill.fills;fill.fills=paint('Dodai','kit/progress-track');fail('Dodai','ProgressBar');fill.fills=old;
const material=pages[2].children[1];const [active,track,stop]=material.children;
track.x++;fail('Material','ProgressBar');track.x--;
for(const pill of [active,track]){pill.cornerRadius=0;fail('Material','ProgressBar');pill.cornerRadius=2;}
material.children=[active,stop,track];fail('Material','ProgressBar');material.children=[active,track,stop];
material.fills=paint('Material','kit/progress-track');fail('Material','ProgressBar');material.fills=[];
ok();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: fixed camera axis gizmo" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-axis-effects-static.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=cols.flatMap(c=>['shape/border-width','color/surface','color/border-strong','color/surface-raised','color/border','color/primary','color/danger','color/success'].map(n=>({name:n,id:c.id+n,variableCollectionId:c.id,valuesByMode:{base:n==='shape/border-width'?2:{}}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const pages=systems.map(s=>{
 const disc={name:'Gizmo disc',type:'ELLIPSE',x:0,y:0,width:130,height:130,fills:paint(s,'color/surface'),strokes:paint(s,'color/border-strong'),strokeWeight:2};
 const rect=(name,x,y,width,height,ink)=>({name:'Gizmo stem '+name,type:'RECTANGLE',x,y,width,height,fills:paint(s,ink)});
 const axis=(name,x,y,d,ink,positive)=>({name:'Gizmo axis '+name,type:'ELLIPSE',x,y,width:d,height:d,fills:positive?paint(s,ink):[],strokes:positive?[]:paint(s,ink),strokeWeight:positive?0:3.094});
 const label=(n,x,y)=>({name:'Gizmo label '+n,type:'TEXT',characters:n[1],x,y,width:8,height:16,fontSize:14.3});
 const children=[disc,rect('+X',65,63.05,37.7,3.9,'color/danger'),rect('+Z',63.05,27.3,3.9,37.7,'color/primary'),rect('-X',27.3,63.05,37.7,3.9,'color/danger'),
 axis('+Y',52,52,26,'color/success',true),label('+Y',61,57),axis('+X',89.7,52,26,'color/danger',true),label('+X',98.7,57),axis('+Z',52,14.3,26,'color/primary',true),label('+Z',61,19.3),axis('-X',18.2,55.9,18.2,'color/danger',false),axis('-Y',55.9,55.9,18.2,'color/success',false),
 {name:'Gizmo home',type:'ELLIPSE',x:4.08806,y:4.08806,width:29.9,height:29.9,fills:paint(s,'color/surface-raised'),strokes:paint(s,'color/border'),strokeWeight:2},
 {name:'Gizmo home icon',type:'FRAME',x:10.81556,y:10.81556,width:16.445,height:16.445}];
 return {name:s+' / Components',children:[{name:'AxisGizmo',type:'FRAME',width:130,height:130,clipsContent:false,children}]};
});
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const ok=()=>{const out=check(figma);if(out.length)throw Error('valid '+JSON.stringify(out))};
const fail=s=>{if(!check(figma).some(e=>e.startsWith(s+': AxisGizmo')))throw Error('mutation accepted')};
ok();let axis=pages[0].children[0].children.find(n=>n.name==='Gizmo axis +Z');axis.y++;fail('Cyberpunk');axis.y--;
axis=pages[1].children[0].children.find(n=>n.name==='Gizmo axis -X');const old=axis.strokes;axis.strokes=paint('Dodai','color/success');fail('Dodai');axis.strokes=old;
const children=pages[2].children[0].children;[children[4],children[6]]=[children[6],children[4]];fail('Material');[children[4],children[6]]=[children[6],children[4]];ok();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: dialog card and column header previews" [] {
    let js = '
const fs=require("fs");
const check=new Function("figma",fs.readFileSync("scripts/design/check-dialog-column-previews.js","utf8"));
const systems=["Cyberpunk","Dodai","Material","Neobrutalism","Swiss"];
// Default mode expectations are independent of the builder.
const data={Cyberpunk:{corners:["square","square","cut:16","square"],radius:0,sm:8,lg:18,md:15,upper:true},Dodai:{corners:["round:28","round:28","round:28","round:28"],radius:28,sm:12,lg:18,md:15},Material:{corners:["round:28","round:28","round:28","round:28"],radius:28,sm:8,lg:18,md:14,tonal:true},Neobrutalism:{corners:["round:5","round:5","round:5","round:5"],radius:5,sm:8,lg:20,md:16},Swiss:{corners:["square","square","square","square"],radius:0,sm:8,lg:19,md:15}};
const collections=systems.map(s=>({name:s,id:s,defaultModeId:"base"}));
const vars=systems.flatMap(s=>{const d=data[s];const vals={"look/tonal":!!d.tonal,"font/label-case":d.upper?"uppercase":"none","font/size/lg":d.lg,"font/size/md":d.md,"space/sm":d.sm,"space/xs":4,"space/md":16,"space/lg":24,"shape/control-height":40,"font/size/sm":12,"size/bar-thickness":6};["tl","tr","br","bl"].forEach((q,i)=>vals["shape/dialog-corner-"+q]=d.corners[i]);return [...Object.entries(vals).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}})),...["color/text","color/text-muted","color/on-surface-variant","color/surface-raised","color/border-strong"].map(name=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:{a:1}}}))]});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const make=s=>{const d=data[s],title={type:"TEXT",characters:"Dialog title",x:24,y:24,height:32,textCase:d.upper?"UPPER":"ORIGINAL",fontSize:d.tonal?24:d.lg,fills:paint(s,"color/text")};const bodyText={type:"TEXT",characters:"Dialog body text explaining the choice.",fontSize:d.tonal?14:d.md,fills:paint(s,d.tonal?"color/on-surface-variant":"color/text-muted")};if(d.tonal){title.lineHeight={unit:"PIXELS",value:32};bodyText.lineHeight={unit:"PIXELS",value:20}}const body={type:"FRAME",name:"Body",x:24,y:72,width:372,height:20,layoutMode:"VERTICAL",layoutSizingHorizontal:"FILL",layoutSizingVertical:"HUG",itemSpacing:d.sm,fills:[],children:[bodyText]};const a={type:"TEXT",characters:"Cancel",width:50,x:262-d.sm};const b={type:"TEXT",characters:"Confirm",width:60,x:312};const acts={type:"FRAME",name:"Actions",x:24,y:108,width:372,height:28,layoutMode:"HORIZONTAL",layoutSizingHorizontal:"FILL",layoutSizingVertical:"HUG",primaryAxisAlignItems:"MAX",itemSpacing:d.sm,fills:[],children:[a,b]};const dlg={type:"COMPONENT",name:"DialogCard",width:420,height:160,layoutMode:"VERTICAL",layoutSizingHorizontal:"FIXED",layoutSizingVertical:"HUG",itemSpacing:16,paddingLeft:24,paddingRight:24,paddingTop:24,paddingBottom:24,cornerRadius:d.radius,children:[title,body,acts]};if(s==="Cyberpunk")dlg.children.unshift({type:"VECTOR",width:420,height:160,vectorPaths:[{data:"M0 0L420 0L420 0L420 144L404 160L0 160L0 160L0 0Z"}]});return dlg;};
// Expected default Column::new non-last header cell, independent fixture dimensions.
const column=s=>({name:"Column",type:"FRAME",width:140,height:34,layoutMode:"NONE",fills:paint(s,"color/surface-raised"),children:[{name:"Column label",type:"TEXT",characters:"Name",fontSize:12,textCase:data[s].upper?"UPPER":"ORIGINAL",width:36,height:20,x:4,y:7,fills:paint(s,"color/text-muted")},{name:"Column resize grip",type:"RECTANGLE",width:1,height:24,x:137,y:5,fills:paint(s,"color/border-strong")},{name:"Column grip hit area",type:"FRAME",width:6,height:34,x:134,y:0,fills:[]}]});
const figma={variables:{getLocalVariableCollections:()=>collections,getLocalVariables:()=>vars},root:{children:systems.map(s=>({name:s+" / Components",children:[make(s),column(s)]}))}};
const dialog=i=>figma.root.children[i].children[0];const child=(i,n)=>dialog(i).children.find(x=>x.name===n);const title=i=>dialog(i).children.find(x=>x.type==="TEXT");const body=i=>child(i,"Body").children[0];const fail=(i,code)=>{if(!check(figma).some(e=>e.startsWith(systems[i]+":")))process.exit(code)};
if(check(figma).length)process.exit(1);
dialog(4).width=520;fail(4,2);dialog(4).width=420;
dialog(0).children[0].vectorPaths[0].data="M0 0L420 0L420 0L420 140L400 160L0 160L0 160L0 0Z";fail(0,3);dialog(0).children[0].vectorPaths[0].data="M0 0L420 0L420 0L420 144L404 160L0 160L0 160L0 0Z";
dialog(1).cornerRadius=16;fail(1,4);dialog(1).cornerRadius=28;
dialog(3).paddingTop=16;fail(3,5);dialog(3).paddingTop=24;
title(2).lineHeight.value=28;fail(2,6);title(2).lineHeight.value=32;
body(2).fills=paint("Material","color/text-muted");fail(2,7);body(2).fills=paint("Material","color/on-surface-variant");
child(1,"Actions").children[1].x-=3;fail(1,8);child(1,"Actions").children[1].x+=3;
child(4,"Actions").primaryAxisAlignItems="MIN";fail(4,9);child(4,"Actions").primaryAxisAlignItems="MAX";
title(0).textCase="ORIGINAL";fail(0,10);title(0).textCase="UPPER";
child(3,"Body").itemSpacing=12;fail(3,11);child(3,"Body").itemSpacing=8;
child(2,"Body").y+=4;fail(2,12);child(2,"Body").y-=4;
const c=figma.root.children[2].children[1];c.children[0].x=5;fail(2,14);c.children[0].x=4;
c.children[1].fills=paint("Material","color/text");fail(2,15);c.children[1].fills=paint("Material","color/border-strong");
c.children[2].width=7;fail(2,16);c.children[2].width=6;
if(check(figma).length)process.exit(13);
'
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: effect structural preview contracts" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-effect-contract-previews.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
// Hand-constructed token modes include both overlay states, independent of generator defaults.
const data={Cyberpunk:{enabled:'on',md:16},Dodai:{enabled:'off',md:16},Material:{enabled:'off',md:16},Neobrutalism:{enabled:'off',md:16},Swiss:{enabled:'off',md:16}};
const cols=systems.map(name=>({name,id:name,defaultModeId:'base'}));
const vars=cols.flatMap(c=>Object.entries({'effect/scanlines':data[c.id].enabled,'space/md':data[c.id].md}).map(([name,value])=>({name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const pages=systems.map(s=>({name:s+' / Components',children:[
 {name:'Scanlines',type:'FRAME',width:160,height:80,clipsContent:true,children:data[s].enabled==='on'?Array.from({length:27},(_,i)=>({name:'Scanline placeholder',type:'RECTANGLE',x:0,y:i*3,width:160,height:1})):[]},
 {name:'FrostedScene',type:'FRAME',width:220,height:110,clipsContent:true,children:[{name:'Scene panel',type:'FRAME',x:50,y:25,width:120,height:60,cornerRadius:16,children:[{name:'Scene content',type:'FRAME',x:0,y:0,width:120,height:60,paddingLeft:16,paddingRight:16,paddingTop:16,paddingBottom:16}]}]}
]}));
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const ok=()=>{const out=check(figma);if(out.length)throw Error('valid '+JSON.stringify(out))};
const fail=(system,part)=>{if(!check(figma).some(e=>e.startsWith(system+': '+part)))throw Error('mutation passed')};ok();
const line=pages[0].children[0].children[1];line.y=4;fail('Cyberpunk','Scanlines');line.y=3;
const empty=pages[1].children[0].children;empty.push({});fail('Dodai','Scanlines');empty.pop();
const panel=pages[2].children[1].children[0];panel.x=51;fail('Material','FrostedScene');panel.x=50;
const content=pages[3].children[1].children[0].children[0];content.paddingLeft=15;fail('Neobrutalism','FrostedScene');content.paddingLeft=16;ok();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: idle navigation item geometry" [] {
    let js = r#'
const fs = require('fs');
const check = new Function('figma', fs.readFileSync('scripts/design/check-nav-item-idle.js', 'utf8'));
const systems = ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss'];
// Default mode token dimensions independently transcribed from the design contracts.
const data = {Cyberpunk:[38.4,16,8,18], Dodai:[48,16,12,24], Material:[56,16,12,24], Neobrutalism:[32,16,8,18], Swiss:[32,16,12,18]};
const cols = systems.map(s => ({name:s,id:s,defaultModeId:'base'}));
const vars = systems.flatMap(s => Object.entries({'nav/item-height':data[s][0],'nav/item-padding':data[s][1],'nav/item-content-gap':data[s][2],'nav/icon-size':data[s][3]}).map(([name,value]) => ({name,variableCollectionId:s,valuesByMode:{base:value}})));
const pages = systems.map(s => {const [h,p,g,i]=data[s]; return {name:s+' / Components',children:[{name:'NavigationItem / idle preview',type:'FRAME',layoutMode:'HORIZONTAL',width:200,height:h,paddingLeft:p,paddingRight:p,itemSpacing:g,children:[{name:'Navigation icon',type:'FRAME',width:i,height:i,x:p,y:(h-i)/2},{name:'Row label',type:'TEXT',characters:'Home',width:30,height:15,x:p+i+g,y:(h-15)/2}]}]}});
const figma = {variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const valid = () => {const e=check(figma); if(e.length)throw Error('valid '+JSON.stringify(e));};
const rejects = s => {if(!check(figma).some(e=>e.startsWith(s+':')))throw Error('mutation accepted '+s);};
valid();
const r=pages[0].children[0];r.itemSpacing++;rejects('Cyberpunk');r.itemSpacing--;
const icon=pages[1].children[0].children[0];icon.y++;rejects('Dodai');icon.y--;
const label=pages[2].children[0].children[1];label.x++;rejects('Material');label.x--;
const saved=pages[3].children[0];pages[3].children=[];rejects('Neobrutalism');pages[3].children=[saved];
valid();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: stopped skeleton examples" [] {
    let js = r#'
const fs=require('fs');const check=new Function('figma',fs.readFileSync('scripts/design/check-stopped-variant-previews.js','utf8'));
// Default tokens and shapes independently transcribed; caller chooses sizes and 8px group gap.
const data={Cyberpunk:{ch:16,bits:'0010',r:0,a:1},Dodai:{ch:0,bits:'0000',r:16,a:0.65882355},Material:{ch:0,bits:'0000',r:12,a:1},Neobrutalism:{ch:0,bits:'0000',r:5,a:1},Swiss:{ch:0,bits:'0000',r:0,a:1}};
const cols=Object.keys(data).map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=cols.flatMap(c=>{const d=data[c.id];return Object.entries({'shape/chamfer':d.ch,'shape/chamfered-corners':d.bits,'shape/radius':d.r,'color/surface-raised':{a:d.a}}).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}}))});
const paint=s=>[{opacity:data[s].a,boundVariables:{color:{id:s+'color/surface-raised'}}}];
const dims=[[200,14,0],[140,14,22],[200,64,44]];
const paths=['M0 0 L200 0 L200 0 L200 9.333333 L195.333333 14 L0 14 L0 14 L0 0 Z','M0 0 L140 0 L140 0 L140 9.333333 L135.333333 14 L0 14 L0 14 L0 0 Z','M0 0 L200 0 L200 0 L200 48 L184 64 L0 64 L0 64 L0 0 Z'];
const rounded={Dodai:[3.5,3.5,16],Material:[3.5,3.5,12],Neobrutalism:[3.5,3.5,5],Swiss:[0,0,0]};
const pages=cols.map(c=>({name:c.name+' / Components',children:[{name:'Skeleton examples',type:'FRAME',layoutMode:'VERTICAL',itemSpacing:8,children:dims.map(([w,h,y],i)=>{const n={name:'Skeleton example '+(i+1),type:'FRAME',x:0,y,width:w,height:h,cornerRadius:c.id==='Cyberpunk'?0:rounded[c.id][i],fills:c.id==='Cyberpunk'?[]:paint(c.id),strokes:[],children:[]};if(c.id==='Cyberpunk')n.children.push({type:'VECTOR',x:0,y:0,width:w,height:h,fills:paint(c.id),strokes:[],vectorPaths:[{data:paths[i]}]});return n})}]}));
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const ok=()=>{const e=check(figma);if(e.length)throw Error('valid '+JSON.stringify(e))};const fail=s=>{if(!check(figma).some(e=>e.startsWith(s+':')))throw Error('mutation missed '+s)};
ok();let n=pages[0].children[0].children[2].children[0];let old=n.vectorPaths[0].data;n.vectorPaths[0].data='M 0 0 Z';fail('Cyberpunk');n.vectorPaths[0].data=old;
n=pages[1].children[0].children[0];n.fills[0].opacity=1;fail('Dodai');n.fills[0].opacity=data.Dodai.a;
n=pages[2].children[0].children[1];n.y++;fail('Material');n.y--;
n=pages[3].children[0].children[2];n.cornerRadius=8;fail('Neobrutalism');n.cornerRadius=5;
n=pages[4].children[0].children[1];old=n.fills;n.fills=[];fail('Swiss');n.fills=old;ok();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: components text input rest geometry" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-components-text-input.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
// Independently transcribed default control tokens and expected serialized offsets.
const data={Cyberpunk:{h:48,size:15,lh:22,pad:8,bw:2,corners:['square','square','cut:16','square'],radius:0,x:8},Dodai:{h:48,size:15,lh:22,pad:12,bw:1,corners:['round:16','round:16','round:16','round:16'],radius:16,x:13},Material:{h:40,size:14,lh:20,pad:8,bw:1,corners:['round:4','round:4','square','square'],radius:4,x:9},Neobrutalism:{h:40,size:16,lh:23,pad:8,bw:2,corners:['round:5','round:5','round:5','round:5'],radius:5,x:10},Swiss:{h:40,size:15,lh:22,pad:8,bw:1,corners:['square','square','square','square'],radius:0,x:9}};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=systems.flatMap(s=>{const d=data[s],v={'shape/control-height':d.h,'shape/border-width':d.bw,'space/sm':d.pad,'font/size/md':d.size,'kit/select-bg':{},'kit/select-border':{},'kit/input-placeholder':{}};['tl','tr','br','bl'].forEach((q,i)=>v['shape/input-corner-'+q]=d.corners[i]);return Object.entries(v).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}))});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const make=s=>{const d=data[s],label={name:'Placeholder',type:'TEXT',characters:'Placeholder',layoutPositioning:'ABSOLUTE',fontSize:d.size,lineHeight:{unit:'PIXELS',value:d.lh},height:d.lh,x:d.x,y:(d.h-d.lh)/2,fills:paint(s,'kit/input-placeholder')};const n={name:'TextInput',type:'FRAME',width:200,height:d.h,cornerRadius:d.radius,fills:paint(s,'kit/select-bg'),strokes:paint(s,'kit/select-border'),strokeWeight:d.bw,strokeAlign:'INSIDE',children:[label]};if(s==='Cyberpunk'){n.fills=[];n.strokes=[];n.children.unshift({type:'VECTOR',width:200,height:48,fills:paint(s,'kit/select-bg'),strokes:paint(s,'kit/select-border'),strokeWeight:2,strokeAlign:'INSIDE',vectorPaths:[{data:'M0 0L200 0L200 0L200 32L184 48L0 48L0 48L0 0Z'}]})}return n};
const pages=systems.map(s=>({name:s+' / Components',children:[make(s)]}));
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const ok=()=>{const out=check(figma);if(out.length)throw Error('valid '+JSON.stringify(out))};
const fail=s=>{if(!check(figma).some(e=>e.startsWith(s+':')))throw Error('mutation accepted '+s)};
ok();let field=pages[0].children[0],vector=field.children[0],path=vector.vectorPaths[0].data;vector.vectorPaths[0].data='M0 0L200 0Z';fail('Cyberpunk');vector.vectorPaths[0].data=path;
let label=pages[1].children[0].children[0];label.x++;fail('Dodai');label.x--;
field=pages[2].children[0];field.strokes=paint('Material','kit/select-bg');fail('Material');field.strokes=paint('Material','kit/select-border');
field=pages[3].children[0];field.cornerRadius=4;fail('Neobrutalism');field.cornerRadius=5;
label=pages[4].children[0].children[0];label.lineHeight.value=20;fail('Swiss');label.lineHeight.value=22;
for(const [i,s] of systems.entries()){const label=pages[i].children[0].children.find(n=>n.name==='Placeholder');label.fills=paint(s,'kit/select-bg');fail(s);label.fills=paint(s,'kit/input-placeholder');}ok();
const materialToken=vars.find(v=>v.name==='kit/input-placeholder' && v.variableCollectionId==='Material');vars.splice(vars.indexOf(materialToken),1);fail('Material');vars.push(materialToken);
const saved=pages[4].children.pop();fail('Swiss');pages[4].children.push(saved);ok();
console.log('Components TextInput mock passed mutations and restoration');

'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: highlighted select option bindings" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-select-option-states.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
const data={Cyberpunk:{md:16,xs:4,sm:8,font:15},Dodai:{md:16,xs:8,sm:8,font:15},Material:{md:16,xs:4,sm:8,font:14},Neobrutalism:{md:16,xs:4,sm:8,font:16},Swiss:{md:16,xs:4,sm:8,font:15}};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=cols.flatMap(c=>Object.entries({'space/md':data[c.id].md,'space/xs':data[c.id].xs,'space/sm':data[c.id].sm,'font/size/md':data[c.id].font,'size/menu-row-min-height':40,'kit/row-on-bg':{},'color/text':{}}).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const pages=systems.map(s=>{const d=data[s];return {name:s+' / Components',children:[{name:'SelectOption highlighted preview',type:'FRAME',width:200,height:40,paddingLeft:d.md,paddingRight:d.md,paddingTop:d.xs/2,paddingBottom:d.xs/2,itemSpacing:d.sm,fills:paint(s,'kit/row-on-bg'),children:[{name:'Option label',type:'TEXT',height:20,characters:'Alpha',x:d.md,fontSize:d.font,fills:paint(s,'color/text')}]}]}});
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const ok=()=>{const out=check(figma);if(out.length)throw Error('valid '+JSON.stringify(out))};
const fail=s=>{if(!check(figma).some(e=>e.startsWith(s+':')))throw Error('mutation accepted '+s)};
ok();let row=pages[0].children[0];row.fills=paint('Cyberpunk','color/text');fail('Cyberpunk');row.fills=paint('Cyberpunk','kit/row-on-bg');
row=pages[1].children[0];row.paddingLeft++;fail('Dodai');row.paddingLeft--;
row=pages[2].children[0];row.children[0].fills=paint('Material','kit/row-on-bg');fail('Material');row.children[0].fills=paint('Material','color/text');
row=pages[3].children[0];row.children[0].x++;fail('Neobrutalism');row.children[0].x--;
row=pages[4].children[0];let label=row.children.pop();fail('Swiss');row.children.push(label);ok();
const min=vars.find(v=>v.id==='Swisssize/menu-row-min-height');min.valuesByMode.base=55;fail('Swiss');row.height=55;ok();
min.valuesByMode.base=10;row.height=24;ok();row.height=10;fail('Swiss');row.height=24;
min.valuesByMode.base=40;row.height=40;ok();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: responsive shell narrow open and closed layout" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-adaptive-shell-narrow.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
// Hand-entered example dimensions and two independent token values per collection.
const data={Cyberpunk:[16,16],Dodai:[16,20],Material:[16,18],Neobrutalism:[20,20],Swiss:[16,16]};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=cols.flatMap(c=>Object.entries({'space/md':data[c.id][0],'size/icon-sm':data[c.id][1],'color/text':{}}).map(([name,value])=>({name,id:c.id+name,variableCollectionId:c.id,valuesByMode:{base:value}})));
const paint=s=>[{boundVariables:{color:{id:s+'color/text'}}}];
const frame=(name,x,y,width,height,children=[])=>({name,type:'FRAME',x,y,width,height,children});
function shell(s,open){const [pad,sz]=data[s];const icon={name:'Shell menu icon',type:'FRAME',x:pad,y:(48-sz)/2,width:sz,height:sz,children:[{fills:paint(s)}]};
 const bar=frame('Shell menu',0,0,360,48,[icon]);const content=frame('Shell content',0,48,360,192);const nodes=[bar,content];
 if(open)nodes.push(frame('Shell overlay',0,0,360,240,[frame('Shell drawer',0,0,220,240),frame('Shell backdrop',220,0,140,240)]));
 return frame('ResponsiveShell / Narrow '+(open?'open':'closed'),0,0,360,240,nodes)}
const pages=systems.map(s=>({name:s+' / Components',children:[shell(s,false),shell(s,true)]}));
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const ok=()=>{const out=check(figma);if(out.length)throw Error('valid '+JSON.stringify(out))};
const fail=(s,name)=>{if(!check(figma).some(e=>e.startsWith(s+': ResponsiveShell / Narrow '+name)))throw Error('mutation passed')};
ok();let node=pages[0].children[1].children[2].children[0];node.width=219;fail('Cyberpunk','open');node.width=220;
node=pages[1].children[0].children[1];node.y=47;fail('Dodai','closed');node.y=48;
node=pages[2].children[1].children[0].children[0];node.children[0].fills=[];fail('Material','open');node.children[0].fills=paint('Material');
node=pages[3].children[1].children;[node[1],node[2]]=[node[2],node[1]];fail('Neobrutalism','open');[node[1],node[2]]=[node[2],node[1]];ok();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: timeline status tones" [] {
    let js = r#'
const fs=require('fs'),check=new Function('figma',fs.readFileSync('scripts/design/check-timeline-statuses.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'];
// Hand-transcribed default-mode dimensions, independent of the fixture builder.
const data={Cyberpunk:{md:16,f:15,h:24,ch:16,bits:'0010',r:0,upper:true},Dodai:{md:16,f:15,h:24,ch:0,bits:'0000',r:16,upper:false},Material:{md:16,f:14,h:23,ch:0,bits:'0000',r:12,upper:false},Neobrutalism:{md:16,f:16,h:26,ch:0,bits:'0000',r:5,upper:false},Swiss:{md:16,f:15,h:24,ch:0,bits:'0000',r:0,upper:true}};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=systems.flatMap(s=>{let d=data[s],v={'space/md':d.md,'font/size/md':d.f,'shape/chamfer':d.ch,'shape/chamfered-corners':d.bits,'shape/radius':d.r,'font/label-case':d.upper?'uppercase':'none'};for(const n of ['color/text','color/success','color/warning','color/danger','color/border-strong','color/background'])v[n]={a:1};return Object.entries(v).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}))});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const pages=systems.map(s=>{const d=data[s],height=d.h+d.md;const rows=[['Success','color/success'],['Warning','color/warning'],['Danger','color/danger']].map(([label,ink],i)=>{const text={name:'Event title',type:'TEXT',characters:label,fontSize:d.f,height:d.h,x:28,textCase:d.upper?'UPPER':'ORIGINAL',lineHeight:{unit:'PERCENT',value:161.80339887498948},fills:paint(s,'color/text')};const body={name:'Event body',x:0,y:0,height,paddingLeft:28,paddingBottom:16,children:[text]};const marker={name:'Event marker',x:0,y:0,width:12,height:12,cornerRadius:d.r?6:0,fills:d.ch?[]:paint(s,ink),strokes:[],children:[]};if(d.ch)marker.children.push({type:'VECTOR',x:0,y:0,width:12,height:12,vectorPaths:[{data:'M0 0 L12 0 L12 0 L12 8 L8 12 L0 12 L0 12 L0 0 Z'}],fills:paint(s,ink),strokes:[]});const rail={name:'Event rail',x:5,y:12,width:2,height:height-12,fills:paint(s,i<2?'color/border-strong':'color/background')};return {name:'Timeline row',x:0,y:i*height,height,itemSpacing:0,children:[body,marker,rail]}});return {name:s+' / Components',children:[{name:'Timeline / statuses',type:'FRAME',layoutMode:'VERTICAL',itemSpacing:0,children:rows}]}});
const figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const ok=()=>{const out=check(figma);if(out.length)throw Error('valid '+JSON.stringify(out))};const fail=s=>{if(!check(figma).some(e=>e.startsWith(s)))throw Error('mutation passed '+s)};
ok();let marker=pages[0].children[0].children[0].children[1].children[0],old=marker.fills;marker.fills=paint('Cyberpunk','color/info');fail('Cyberpunk');marker.fills=old;
marker=pages[1].children[0].children[1].children[1];old=marker.fills;marker.fills=paint('Dodai','color/danger');fail('Dodai');marker.fills=old;
let rail=pages[2].children[0].children[2].children[2];old=rail.fills;rail.fills=paint('Material','color/border-strong');fail('Material');rail.fills=old;
let row=pages[3].children[0].children[1];row.y++;fail('Neobrutalism');row.y--;
let title=pages[4].children[0].children[2].children[0].children[0];title.textCase='ORIGINAL';fail('Swiss');title.textCase='UPPER';ok();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: hovered file drop zone bindings" [] {
    let js = r#'
const fs=require('fs');
const check=new Function('figma',fs.readFileSync('scripts/design/check-file-drop-states.js','utf8'));
const data={Cyberpunk:{xs:4,xl:40,sm:13,md:15,fsxl:24,upper:true,border:2},Dodai:{xs:8,xl:32,sm:13,md:15,fsxl:22,upper:false,border:1},Material:{xs:4,xl:32,sm:13,md:14,fsxl:24,upper:false,border:1},Neobrutalism:{xs:4,xl:40,sm:14,md:16,fsxl:26,upper:false,border:2},Swiss:{xs:4,xl:40,sm:13,md:15,fsxl:26,upper:true,border:1}};
const names=Object.keys(data),cols=names.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=names.flatMap(s=>{const d=data[s];return Object.entries({'space/xs':d.xs,'space/xl':d.xl,'shape/border-width':d.border,'font/size/sm':d.sm,'font/size/md':d.md,'font/size/xl':d.fsxl,'font/label-case':d.upper?'uppercase':'none','color/primary':{},'color/text':{},'color/text-muted':{}}).map(([name,value])=>({name,id:s+name,variableCollectionId:s,valuesByMode:{base:value}}))});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const page=s=>{const d=data[s];return {name:s+' / Components',children:[{name:'FileDropZone / Hover',type:'FRAME',layoutMode:'VERTICAL',itemSpacing:d.xs,paddingLeft:d.xl,paddingRight:d.xl,paddingTop:d.xl,paddingBottom:d.xl,fills:[],strokes:paint(s,'color/primary'),strokeWeight:d.border,children:[{name:'Drop glyph',type:'TEXT',characters:'⇪',fontSize:d.fsxl*1.6,fills:paint(s,'color/primary')},{name:'Drop title',type:'TEXT',characters:'Drop files here',fontSize:d.md,textCase:d.upper?'UPPER':'ORIGINAL',fills:paint(s,'color/text')},{name:'Drop hint',type:'TEXT',characters:'or click to browse',fontSize:d.sm,fills:paint(s,'color/text-muted')}]}]}};
const pages=names.map(page),figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const pass=()=>{const out=check(figma);if(out.length)throw Error('valid '+JSON.stringify(out))};
const fail=s=>{if(!check(figma).some(e=>e.startsWith(s+': FileDropZone')))throw Error('mutation missed '+s)};
pass();let d=pages[0].children[0];d.strokes=paint('Cyberpunk','color/text');fail('Cyberpunk');d.strokes=paint('Cyberpunk','color/primary');
d=pages[1].children[0];d.children[0].fills=paint('Dodai','color/text-muted');fail('Dodai');d.children[0].fills=paint('Dodai','color/primary');
d=pages[2].children[0];d.paddingTop++;fail('Material');d.paddingTop--;
d=pages[3].children[0];d.children[1].characters='changed';fail('Neobrutalism');d.children[1].characters='Drop files here';
d=pages[4].children[0];d.children[1].textCase='ORIGINAL';fail('Swiss');d.children[1].textCase='UPPER';pass();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}

def "test design build: explicit button size metrics" [] {
    let js = r#'
const fs = require('fs');
const check = new Function('figma', fs.readFileSync('scripts/design/check-button-sizes.js','utf8'));
const systems=['Cyberpunk','Dodai','Material','Neobrutalism','Swiss'], sizes=['xs','sm','md','lg','xl'];
// Independently transcribed resolved default-theme metrics, not computed from the fixture.
const data={
 Cyberpunk:{h:[36,48,60,76.8,96],p:[12,16,20,28,36],t:[13,15,18,24,36],corners:['square','square','cut:8','square'],bw:2,outline:true,upper:true},
 Dodai:{h:[36,48,60,76.8,96],p:[12,16,20,28,36],t:[13,15,18,22,28],corners:['round:12','round:12','round:12','round:12'],bw:1,outline:false,upper:false},
 Material:{h:[32,40,56,96,136],p:[12,16,24,48,64],t:[14,14,16,24,32],corners:['round:20','round:20','round:20','round:20'],bw:1,outline:false,upper:false},
 Neobrutalism:{h:[30,40,50,64,80],p:[12,16,20,28,36],t:[14,16,20,26,38],corners:['square','square','square','square'],bw:3,outline:true,upper:false},
 Swiss:{h:[28,36,44,56,72],p:[10,16,20,28,36],t:[11,13,15,19,26],corners:['square','square','square','square'],bw:1,outline:false,upper:true}
};
const cols=systems.map(s=>({name:s,id:s,defaultModeId:'base'}));
const vars=cols.flatMap(({id})=>{const d=data[id], v={'shape/border-width':d.bw,'space/sm':8,'font/label-case':d.upper?'uppercase':'original','button/primary-idle-bg':{a:1},'button/primary-idle-fg':{a:1},'button/primary-idle-border':{a:d.outline?1:0}};sizes.forEach((s,i)=>{v[`size/control-${s}-height`]=d.h[i];v[`size/control-${s}-padding`]=d.p[i];v[`size/control-${s}-text-size`]=d.t[i]});['tl','tr','br','bl'].forEach((q,i)=>v[`shape/button-corner-${q}`]=d.corners[i]);return Object.entries(v).map(([name,value])=>({name,id:id+name,variableCollectionId:id,valuesByMode:{base:value}}))});
const paint=(s,n)=>[{boundVariables:{color:{id:s+n}}}];
const page=s=>{const d=data[s];return {name:s+' / Components',children:[{name:'Button / explicit sizes',type:'FRAME',layoutMode:'VERTICAL',primaryAxisAlignItems:'MIN',itemSpacing:8,children:sizes.map((size,i)=>{
 const h=d.h[i], cut=d.corners.some(c=>c.startsWith('cut:')), inset=d.outline&&!cut?d.bw:0, pad=d.p[i]+inset,w=50+2*pad;
 const label={name:'Button label',type:'TEXT',characters:'Button',width:50,height:10,x:pad,y:(h-10)/2,fontSize:d.t[i],textCase:d.upper?'UPPER':'ORIGINAL',lineHeight:{unit:'PERCENT',value:(1+Math.sqrt(5))*50},fills:paint(s,'button/primary-idle-fg')};
 const c={name:'Button '+size,type:'FRAME',width:w,height:h,layoutMode:'HORIZONTAL',layoutSizingHorizontal:'HUG',layoutSizingVertical:'FIXED',primaryAxisAlignItems:'CENTER',counterAxisAlignItems:'CENTER',paddingTop:0,paddingBottom:0,paddingLeft:pad,paddingRight:pad,fills:paint(s,'button/primary-idle-bg'),strokes:paint(s,'button/primary-idle-border'),strokeWeight:d.outline?d.bw:0,strokeAlign:'INSIDE',cornerRadius:Math.min(h/2,Math.max(0,...d.corners.filter(x=>x.startsWith('round:')).map(x=>Number(x.split(':')[1])))),children:[label]};
 if(cut){const [tl,tr,br,bl]=d.corners.map(x=>x.startsWith('cut:')?Math.min(Number(x.split(':')[1]),Math.min(w,h)/3):0);c.fills=[];c.strokes=[];c.children.unshift({type:'VECTOR',width:w,height:h,fills:paint(s,'button/primary-idle-bg'),strokes:paint(s,'button/primary-idle-border'),strokeWeight:d.bw,strokeAlign:'INSIDE',vectorPaths:[{data:`M ${tl} 0 L ${w-tr} 0 L ${w} ${tr} L ${w} ${h-br} L ${w-br} ${h} L ${bl} ${h} L 0 ${h-bl} L 0 ${tl} Z`}]})} return c;
})}]}};
const pages=systems.map(page),figma={variables:{getLocalVariableCollections:()=>cols,getLocalVariables:()=>vars},root:{children:pages}};
const valid=()=>{const out=check(figma);if(out.length)throw Error('valid '+JSON.stringify(out))};
const fail=s=>{if(!check(figma).some(e=>e.startsWith(s+':')))throw Error('mutation accepted '+s)};
valid();
const metric=vars.find(v=>v.id==='Swisssize/control-sm-height');metric.valuesByMode.base=40;fail('Swiss');metric.valuesByMode.base=36;
let c=pages[1].children[0].children[2];c.paddingLeft++;fail('Dodai');c.paddingLeft--;
c=pages[2].children[0].children[3];c.children[0].fontSize++;fail('Material');c.children[0].fontSize--;
c=pages[3].children[0].children[0];const old=c.fills;c.fills=paint('Neobrutalism','button/primary-idle-fg');fail('Neobrutalism');c.fills=old;
const all=pages[0].children[0].children, removed=all.pop();fail('Cyberpunk');all.push(removed);valid();
'#
    let result = (do { ^node -e $js } | complete)
    assert equal $result.exit_code 0
}
