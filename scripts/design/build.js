// Run by `nu scripts/design.nu build` through `openpencil eval` (Figma Plugin API), after the
// token files are imported as variables and `CATALOG` (dist/design/components.json) is prepended.
// Everything here reads variables or the catalog; no value is written by hand. Every design
// system (one variable collection, one mode per theme) gets its own pages, bound to its own
// variables, so switching a mode in the editor recolours that system's components.

const firstPage = figma.currentPage;
const vars = figma.variables.getLocalVariables();
const collections = figma.variables.getLocalVariableCollections();
let collection;
let inBase;
const v = (name) => {
  const found = inBase.find((x) => x.name === name);
  if (!found) throw new Error(`no variable ${name}`);
  return found;
};
const use = (sys) => {
  collection = collections.find((c) => c.name === sys);
  inBase = vars.filter((x) => x.variableCollectionId === collection.id);
};

await figma.loadFontAsync({ family: 'Inter', style: 'Regular' });
// Opt-in: use gpui's first family, not a later CSS fallback. Missing faces fail explicitly.
const selectedFonts = {};
if (FONT_SYSTEM) {
  use(FONT_SYSTEM);
  for (const role of ['display', 'body', 'mono']) {
    const family = v(`font/family/${role}`).valuesByMode[collection.defaultModeId].split(',')[0].trim();
    const name = { family, style: 'Regular' };
    try { await figma.loadFontAsync(name); }
    catch (err) { throw new Error(`${FONT_SYSTEM} ${role} font "${family}" could not be loaded: ${err}`); }
    selectedFonts[role] = name;
  }
}

function bindFill(node, name) {
  const paint = figma.variables.setBoundVariableForPaint({ type: 'SOLID', color: { r: 0, g: 0, b: 0 } }, 'color', v(name));
  node.fills = [paint];
}
function bindStroke(node, name) {
  const paint = figma.variables.setBoundVariableForPaint({ type: 'SOLID', color: { r: 0, g: 0, b: 0 } }, 'color', v(name));
  node.strokes = [paint];
}
function text(content, size, fillVar) {
  const t = figma.createText();
  t.characters = content;
  t.fontSize = size;
  bindFill(t, fillVar);
  return t;
}

function buildSystem(sys, label) {
  use(sys);
  // Every catalog component must have a frame (or a Behaviour row) in the file: the build fails
  // when one has not, so the spec cannot fall behind the components.
  const covered = new Set();
  const cover = (name) => {
    for (const t of name.split(/[^A-Za-z0-9]+/)) if (t) covered.add(t.toLowerCase());
    covered.add(name.replace(/[^A-Za-z0-9]/g, '').toLowerCase());
  };
  const packName = { cyberpunk: 'stroked', material: 'material', dodai: 'material', neobrutalism: 'bold', swiss: 'stroked' }[sys];
  const paintIcon = (n, lined) => {
    if (n.type === 'FRAME' || n.type === 'GROUP') n.fills = [];
    else {
      if (lined) n.fills = [];
      else bindFill(n, 'color/text');
      if (n.strokes && n.strokes.length) bindStroke(n, 'color/text');
    }
    if (n.children) for (const c of n.children) paintIcon(c, lined);
  };
  // The icons are the design's own pack (dodai-icons), painted with a colour variable, so the
  // spec shows what every toolkit draws instead of a font glyph.
  const missingIcons = new Set();
  const ico = (id, size = 16, fill = 'color/text') => {
    const found = ICONS[packName].find((x) => x.id === id);
    if (!found) { missingIcons.add(id); { const e = figma.createEllipse(); e.resize(size, size); bindFill(e, fill); return e; } }
    const n = figma.createNodeFromSvg(found.svg);
    const lined = found.svg.includes('fill="none"');
    paintIcon(n, lined);
    if (lined) { const tint = (m) => { if (m.strokes && m.strokes.length) bindStroke(m, fill); if (m.children) m.children.forEach(tint); }; tint(n); }
    else { const tint = (m) => { if (m.fills && m.fills.length && m.type !== 'FRAME' && m.type !== 'GROUP') bindFill(m, fill); if (m.children) m.children.forEach(tint); }; tint(n); }
    n.rescale(size / n.width);
    return n;
  };
  // --- Foundations: colour roles as swatches bound to the variables.
  const foundations = figma.createPage();
  foundations.name = `${label} / Foundations`;
  figma.currentPage = foundations;
  const roles = inBase.filter((x) => x.name.startsWith('color/') && x.resolvedType === 'COLOR');
  const sheet = figma.createFrame();
  sheet.name = 'Colour roles';
  sheet.layoutMode = 'HORIZONTAL';
  sheet.layoutWrap = 'WRAP';
  sheet.itemSpacing = 12;
  sheet.counterAxisSpacing = 12;
  sheet.paddingLeft = sheet.paddingRight = sheet.paddingTop = sheet.paddingBottom = 24;
  sheet.resize(1200, 100);
  sheet.layoutSizingVertical = 'HUG';
  bindFill(sheet, 'color/background');
  for (const r of roles) {
    const cell = figma.createFrame();
    cell.name = r.name;
    cell.layoutMode = 'VERTICAL';
    cell.itemSpacing = 4;
    cell.fills = [];
    const chip = figma.createRectangle();
    chip.resize(110, 40);
    bindFill(chip, r.name);
    bindStroke(chip, 'color/border');
    cell.appendChild(chip);
    cell.appendChild(text(r.name.replace('color/', ''), 11, 'color/text'));
    sheet.appendChild(cell);
  }
  foundations.appendChild(sheet);

  // --- Button: one component per variant and state, bound to the button/* tokens.
  const buttons = figma.createPage();
  buttons.name = `${label} / Button`;
  figma.currentPage = buttons;
  const parts = new Map(); // "variant-state" -> true
  for (const x of inBase) {
    const m = /^button\/(.+)-(bg|fg|border)$/.exec(x.name);
    if (m) parts.set(m[1], true);
  }
  const states = ['idle', 'hovered', 'pressed', 'focused', 'disabled'];
  const variantNames = [...new Set([...parts.keys()].map((k) => k.replace(/-(idle|hovered|pressed|focused|disabled)$/, '')))];
  const comps = [];
  variantNames.forEach((variant, row) => {
    states.forEach((state, col) => {
      if (!parts.has(`${variant}-${state}`)) return;
      const c = figma.createComponent();
      c.name = `Variant=${variant}, State=${state}`;
      c.layoutMode = 'HORIZONTAL';
      c.layoutSizingHorizontal = 'HUG';
      c.resize(c.width, v('shape/control-height').valuesByMode[collection.defaultModeId]);
      c.layoutSizingVertical = 'FIXED';
      c.primaryAxisAlignItems = 'CENTER';
      c.counterAxisAlignItems = 'CENTER';
      c.itemSpacing = 0;
      // Default Button padding comes from Theme::button_padding; border layout inset is inferred.
      // A rounded/square border occupies layout space; a chamfer is painted on a canvas.
      const edge = `button/${variant}-${state}-border`;
      const outlined = Object.values(v(edge).valuesByMode).some(x => x.a > 0);
      const cut = ['tl', 'tr', 'br', 'bl'].some(q => String(v(`shape/button-corner-${q}`).valuesByMode[collection.defaultModeId]).startsWith('cut:'));
      const inset = outlined && !cut ? v('shape/border-width').valuesByMode[collection.defaultModeId] : 0;
      c.paddingLeft = c.paddingRight = v('size/button-default-padding').valuesByMode[collection.defaultModeId] + inset;
      c.paddingTop = c.paddingBottom = 0;
      c.fills = []; c.strokes = [];
      const label = text('Button', v('font/size/md').valuesByMode[collection.defaultModeId], `button/${variant}-${state}-fg`);
      if (v('font/label-case').valuesByMode[collection.defaultModeId] === 'uppercase') label.textCase = 'UPPER';
      if (sys === FONT_SYSTEM) label.fontName = selectedFonts.body;
      label.lineHeight = { unit: 'PERCENT', value: (1 + Math.sqrt(5)) * 50 };
      c.appendChild(label);
      c.primaryAxisSizingMode = 'AUTO';
      c.counterAxisSizingMode = 'FIXED';
      buttons.appendChild(c);
      c.x = col * 150;
      c.y = row * 70;
      comps.push(c);
    });
  });
  const set = figma.combineAsVariants(comps, buttons);
  set.name = 'Button';

  // --- Surfaces: one component (set) per Kit family, bound to the kit/* tokens (the data gpui draws from).
  const bind = (node, field, name) => openpencil.bindVariable(node, field, v(name));
  const surfaces = figma.createPage();
  surfaces.name = `${label} / Surfaces`;
  figma.currentPage = surfaces;
  const kits = new Map(); // base -> [variant, kit name]
  for (const x of inBase) {
    const m = /^kit\/(.+)-bg$/.exec(x.name);
    if (!m) continue;
    const parts = m[1].split('-');
    const base = parts[0];
    const rest = parts.slice(1).join('-') || 'default';
    if (!kits.has(base)) kits.set(base, []);
    kits.get(base).push([rest, m[1]]);
  }
  const ROUND = new Set(['avatar', 'dot', 'count', 'step']);
  let surfaceY = 0;
  const surfaceSets = [];
  for (const [base, list] of kits) {
    const made = list.map(([variant, kit], col) => {
      const c = figma.createComponent();
      c.name = list.length > 1 ? `Variant=${variant}` : base;
      c.layoutMode = 'HORIZONTAL';
      c.primaryAxisAlignItems = 'CENTER';
      c.counterAxisAlignItems = 'CENTER';
      c.strokeWeight = 1;
      bindFill(c, `kit/${kit}-bg`);
      bindStroke(c, `kit/${kit}-border`);
      bind(c, 'paddingLeft', `kit/${kit}-pad-x`);
      bind(c, 'paddingRight', `kit/${kit}-pad-x`);
      bind(c, 'paddingTop', `kit/${kit}-pad-y`);
      bind(c, 'paddingBottom', `kit/${kit}-pad-y`);
      if (ROUND.has(base)) c.cornerRadius = 999;
      else bind(c, 'cornerRadius', 'shape/radius');
      c.appendChild(text(base[0].toUpperCase() + base.slice(1) + (variant === 'default' ? '' : ` ${variant}`), 13, `kit/${kit}-fg`));
      c.primaryAxisSizingMode = 'AUTO';
      c.counterAxisSizingMode = 'AUTO';
      surfaces.appendChild(c);
      c.x = col * 200;
      c.y = surfaceY;
      return c;
    });
    surfaceY += 70;
    if (made.length > 1) {
      const set = figma.combineAsVariants(made, surfaces);
      set.name = base[0].toUpperCase() + base.slice(1);
      set.y = surfaceY - 70;
      surfaceSets.push(set);
    }
  }

  // --- Controls: sized from the size/* tokens, coloured from the roles (the gpui control geometry).
  const controls = figma.createPage();
  controls.name = `${label} / Controls`;
  figma.currentPage = controls;
  const mk = (name, w, h, x, y) => {
    const c = figma.createComponent();
    c.name = name;
    c.resize(w, h);
    c.x = x;
    c.y = y;
    c.fills = [];
    controls.appendChild(c);
    return c;
  };
  const num = (name) => v(name).valuesByMode[collection.defaultModeId];
  const labelCase = v('font/label-case').valuesByMode[collection.defaultModeId];
  // gpui formats heading and label text according to this theme token.
  const upper = (t) => { if (labelCase === 'uppercase') t.textCase = 'UPPER'; return t; };
  const sz = (n) => num(`size/${n}`);
  const parts2 = [];
  // A kit outline is drawn when any mode has an opaque one. A transparent outline is still bound in
  // the modes that have none (it draws nothing there), so every mode of the collection stays faithful.
  const hasOutline = (name) => Object.values(v(name).valuesByMode).some((x) => x.a > 0);
  // A kit box's shape as gpui draws it: `cuts` are the chamfer sizes clockwise from top-left (0 = square)
  // and `radius` the frame's own radius. Cut corners become one vector polygon carrying the fill and the
  // outline; otherwise the frame does. The outline is `shape/border-width` wide, drawn inside (gpui insets
  // the polygon outline by half its width), and drawn only when some mode has an opaque one (`hasOutline`).
  const paintShape = (c, bg, edge, cuts, radius, opacity = 1, strokeWidth = null) => {
    const w = c.width, h = c.height;
    const fill = (node) => {
      bindFill(node, bg);
      if (opacity !== 1) node.fills = node.fills.map((p) => ({ ...p, opacity }));
    };
    const outline = (node) => {
      // A vector starts with a default stroke: clear it when no outline is drawn.
      if (!edge || !hasOutline(edge)) {
        node.strokes = [];
        return;
      }
      bindStroke(node, edge);
      node.strokeWeight = strokeWidth ?? num('shape/border-width');
      node.strokeAlign = 'INSIDE';
    };
    if (cuts.some((cut) => cut > 0)) {
      const [tl, tr, br, bl] = cuts;
      const poly = figma.createVector();
      poly.vectorPaths = [{ windingRule: 'NONZERO', data: `M ${tl} 0 L ${w - tr} 0 L ${w} ${tr} L ${w} ${h - br} L ${w - br} ${h} L ${bl} ${h} L 0 ${h - bl} L 0 ${tl} Z` }];
      fill(poly);
      outline(poly);
      c.fills = [];
      c.insertChild(0, poly);
      poly.layoutPositioning = 'ABSOLUTE';
      poly.x = 0;
      poly.y = 0;
    } else {
      fill(c);
      outline(c);
      c.cornerRadius = radius;
    }
  };
  // gpui `shaped(&t.shape)`, the flat shape: a chamfered shape cuts its `shape/chamfered-corners` by
  // min(chamfer, min(w, h) / 3) (`Clip::outline`); a rounded one is a pill at half the height (`round_shape`,
  // roundness 1); a square one has no corner.
  const flatShape = (w, h) => {
    const chamfer = num('shape/chamfer');
    const bits = String(v('shape/chamfered-corners').valuesByMode[collection.defaultModeId]);
    if (chamfer > 0 && bits.includes('1')) {
      const cut = Math.min(chamfer, Math.min(w, h) / 3);
      return { cuts: [0, 1, 2, 3].map((i) => (bits[i] === '1' ? cut : 0)), radius: 0 };
    }
    return { cuts: [0, 0, 0, 0], radius: num('shape/radius') > 0 ? h / 2 : 0 };
  };
  // gpui `role_shape(role)` (tonal designs): the role table's corners, a cut clamped as `Clip::outline`;
  // round corners collapse to the largest one, capped at half the height.
  const roleShape = (role, w, h) => {
    const parts = ['tl', 'tr', 'br', 'bl'].map((q) => String(v(`shape/${role}-corner-${q}`).valuesByMode[collection.defaultModeId]).split(':'));
    const cuts = parts.map(([kind, size]) => (kind === 'cut' ? Math.min(Number(size), Math.min(w, h) / 3) : 0));
    if (cuts.some((cut) => cut > 0)) return { cuts, radius: 0 };
    const round = Math.max(0, ...parts.filter(([kind]) => kind === 'round').map(([, size]) => Number(size)));
    return { cuts: [0, 0, 0, 0], radius: Math.min(round, h / 2) };
  };
  const row = (name, y, build) => {
    const states = ['off', 'on'];
    const comps = states.map((st, i) => {
      const c = mk(`State=${st}`, 200, 48, i * 220, y);
      build(c, st === 'on');
      return c;
    });
    const set = figma.combineAsVariants(comps, controls);
    set.name = name;
    set.y = y;
    parts2.push(name);
  };
  // gpui `Toggle` (`choice.rs`): tonal designs use the M3 switch (`M3Look::switch`): the design's `switch-track`
  // with a 2 px `OUTLINE` inside, and the thumb at `switch-handle-off|on`, its position compensated for the outline.
  // Other designs use gpui's non-M3 switch: a track `selection-box + 2` tall and `1.9` times as wide, outlined in
  // `shape/border-width` (`toggle_style` = `from_tokens`), and a thumb `round(h × 0.64)` wide, inset
  // `(h − thumb)/2 − 1` from its end. A Rounded or Square track puts its outline in the layout border (`shaped_base`
  // sets `border_widths`), so an absolute thumb sits `border width` further in; a Chamfered track paints its outline
  // over the content (`paint_polygon_over`) and has no layout border, so its thumb is not offset (measured on the
  // Cyberpunk switch). The M3 branch compensates `OUTLINE` for its Rounded border.
  // The track and thumb colours are the design's toggle recipe (`Theme::toggle`, not exported) and stay as the
  // fixture's own roles. Shapes are the flat rule (`flatShape`).
  row('Switch', 0, (c, on) => {
    const tonal = num('look/tonal');
    const bw = num('shape/border-width');
    const h = tonal ? sz('switch-track-h') : sz('selection-box') + 2;
    const w = tonal ? sz('switch-track-w') : h * 1.9;
    const outline = tonal ? 2 : bw;
    const d = tonal ? (on ? sz('switch-handle-on') : sz('switch-handle-off')) : Math.round(h * 0.64);
    const inset = (h - d) / 2 - 1;
    // A chamfered track has no layout border, so its thumb is not offset by the border width.
    const chamfered = flatShape(w, h).cuts.some((cut) => cut > 0);
    const inner = tonal || chamfered ? 0 : bw;
    const x = tonal ? (on ? w - d - (h - d) / 2 : (h - d) / 2) : (on ? w - d - inset - 1 + inner : inset + inner);
    const y = tonal ? (h - d) / 2 : inset + inner;
    const track = figma.createFrame();
    track.name = 'Track';
    track.resize(w, h);
    track.fills = [];
    c.appendChild(track);
    const trackShape = flatShape(w, h);
    paintShape(track, on ? 'color/primary' : 'color/surface-container-highest', 'color/outline', trackShape.cuts, trackShape.radius, 1, outline);
    const handle = figma.createFrame();
    handle.name = 'Handle';
    handle.resize(d, d);
    handle.fills = [];
    c.appendChild(handle);
    const handleShape = flatShape(d, d);
    paintShape(handle, on ? 'color/on-primary' : 'color/outline', null, handleShape.cuts, handleShape.radius);
    handle.x = x;
    handle.y = y;
  });
  // gpui Checkbox::new defaults to Standard; mixed is logically on with a minus mark.
  const checks = ['off', 'on', 'mixed'].map((state, i) => {
    const c = mk(`State=${state}`, 200, 48, i * 220, 70);
    const tonal = num('look/tonal');
    const selected = state !== 'off';
    // Standard M3: 18 px box centred in a 40 px target (CheckboxVariant::dims).
    const n = tonal ? 18 : sz('selection-box');
    const targetSize = tonal ? 40 : n;
    const target = figma.createFrame();
    target.name = 'Checkbox target';
    target.resize(targetSize, targetSize);
    target.fills = [];
    c.appendChild(target);
    const box = figma.createFrame();
    box.name = 'Checkbox box';
    box.resize(n, n);
    box.fills = [];
    target.appendChild(box);
    box.x = box.y = (targetSize - n) / 2;
    // Non-tonal uses scaled_shape: chamfer unchanged, rounded radius capped at n / 4.
    const shape = tonal ? roleShape('checkbox', n, n) : flatShape(n, n);
    if (!tonal && !shape.cuts.some((cut) => cut > 0)) shape.radius = Math.min(num('shape/radius'), n / 4);
    // Material Standard colour roles are exported; other designs' Theme::toggle recipes are not.
    const bg = selected ? 'color/primary' : 'color/surface';
    const edge = tonal ? (selected ? null : 'color/on-surface-variant') : 'color/outline';
    paintShape(box, bg, edge, shape.cuts, shape.radius, tonal && !selected ? 0 : 1, tonal ? 2 : num('shape/border-width'));
    if (selected) {
      const size = n * (tonal ? 0.78 : 0.72);
      const mark = figma.createFrame();
      mark.name = state === 'mixed' ? 'Minus' : 'Check';
      mark.resize(size, size);
      mark.fills = [];
      target.appendChild(mark);
      mark.x = mark.y = (targetSize - size) / 2;
      const glyph = ico(state === 'mixed' ? 'minus' : 'check', size, 'color/on-primary');
      glyph.name = state === 'mixed' ? 'Minus glyph' : 'Check glyph';
      mark.appendChild(glyph);
    }
    return c;
  });
  const checkboxSet = figma.combineAsVariants(checks, controls);
  checkboxSet.name = 'Checkbox';
  checkboxSet.y = 70;
  parts2.push('Checkbox');
  // Radio at rest: the M3 Standard ring is 18 + OUTLINE within a 40 px target;
  // the other designs use selection-box. Both use round_shape for ring and dot.
  row('Radio', 140, (c, on) => {
    const tonal = num('look/tonal');
    const n = tonal ? 20 : sz('selection-box');
    const targetSize = tonal ? 40 : n;
    const target = figma.createFrame();
    target.name = 'Radio target';
    target.resize(targetSize, targetSize);
    target.fills = [];
    c.appendChild(target);
    const ring = figma.createFrame();
    ring.name = 'Ring';
    ring.resize(n, n);
    ring.fills = [];
    target.appendChild(ring);
    ring.x = ring.y = (targetSize - n) / 2;
    const shape = flatShape(n, n);
    // Material Standard uses a transparent track, on-surface-variant/primary ring and primary dot.
    // Non-tonal Theme::toggle is not exported, so those paints remain placeholders.
    paintShape(ring, tonal ? 'color/on-surface' : 'color/surface',
      tonal ? (on ? 'color/primary' : 'color/on-surface-variant') : (on ? 'color/primary' : 'color/outline'),
      shape.cuts, shape.radius, tonal ? 0 : 1, tonal ? 2 : num('shape/border-width'));
    if (on) {
      const d = tonal ? n / 2 : Math.round(n * 0.4);
      const dot = figma.createFrame();
      dot.name = 'Dot';
      dot.resize(d, d);
      dot.fills = [];
      target.appendChild(dot);
      dot.x = dot.y = (targetSize - d) / 2;
      const dotShape = flatShape(d, d);
      paintShape(dot, 'color/primary', null, dotShape.cuts, dotShape.radius);
    }
  });
  row('Slider', 210, (c, on) => {
    // These are two example values (25% and 68.75%), not off/on interaction states.
    // gpui Slider::build uses a 4px rail and 20px thumb for tonal themes, 6px and
    // size/slider-thumb otherwise; size/slider-track is not used by this widget.
    const tonal = num('look/tonal');
    const th = tonal ? 4 : 6, kn = tonal ? 20 : sz('slider-thumb');
    const width = 160, fraction = on ? 110 / 160 : 40 / 160;
    c.resize(width, kn + 4);
    const part = (name, w, h, fill, border) => {
      const node = figma.createFrame();
      node.name = name;
      node.resize(w, h);
      node.fills = [];
      c.appendChild(node);
      const shape = flatShape(w, h);
      paintShape(node, fill, border, shape.cuts, shape.radius);
      return node;
    };
    // bar() uses Theme::progress(None), exported as kit/progress-{track,fill,border}.
    const track = part('Track', width, th, 'kit/progress-track', 'kit/progress-border');
    const fill = part('Fill', width * fraction, th, 'kit/progress-fill', null);
    track.y = fill.y = (kn + 4 - th) / 2;
    // gpui bar() overlays three-pixel separators in track colour after the filled portion.
    const segments = num('look/progress-segments');
    for (let i = 1; i < segments; i++) {
      const gap = figma.createRectangle();
      gap.name = `Segment ${i}`;
      gap.resize(3, th);
      bindFill(gap, 'kit/progress-track');
      c.appendChild(gap);
      gap.x = width * i / segments;
      gap.y = track.y;
    }
    // Thumb paint comes from Theme::toggle(true, Idle), which is not exported for
    // non-tonal designs. Preserve the existing primary placeholder, without guessing a border.
    const knob = part('Thumb', kn, kn, 'color/primary', null);
    knob.x = (width - kn) * fraction;
    knob.y = 2;
  });
  row('Progress', 280, (c, on) => {
    // Two example values, not interaction states. gpui fills its parent width; 160px is this fixture.
    const width = 160, active = on ? 120 : 50;
    const tonal = num('look/tonal');
    const h = tonal ? 4 : sz('bar-thickness');
    c.resize(width, h);
    if (tonal) {
      // Default m3_bar (not Slider bar): separate pills with GAP=4 and a STOP=4 dot, no outline.
      const pill = (name, x, w, ink) => {
        const node = figma.createRectangle();
        node.name = name;
        node.resize(w, h);
        node.cornerRadius = h / 2;
        bindFill(node, ink);
        c.appendChild(node);
        node.x = x;
      };
      pill('Fill', 0, active, 'kit/progress-fill');
      pill('Track', active + 4, width - active - 4, 'kit/progress-track');
      const stop = figma.createEllipse();
      stop.name = 'Stop';
      stop.resize(4, 4);
      bindFill(stop, 'kit/progress-fill');
      c.appendChild(stop);
      stop.x = width - 4;
    } else {
      // bar() uses separate round_shape track and fill; neither clips the other.
      const part = (name, w, ink, edge) => {
        const node = figma.createFrame();
        node.name = name;
        node.resize(w, h);
        node.fills = [];
        c.appendChild(node);
        const shape = flatShape(w, h);
        paintShape(node, ink, edge, shape.cuts, shape.radius);
      };
      part('Track', width, 'kit/progress-track', 'kit/progress-border');
      part('Fill', active, 'kit/progress-fill', null);
      const segments = num('look/progress-segments');
      for (let i = 1; i < segments; i++) {
        const gap = figma.createRectangle();
        gap.name = `Segment ${i}`;
        gap.resize(3, h);
        bindFill(gap, 'kit/progress-track');
        c.appendChild(gap);
        gap.x = width * i / segments;
      }
    }
  });
  // Unlabelled single-line TextInput: role shape in every design, control height, space/sm
  // padding, and size_md with the rounded 1.45 line height. Kit::Select exports the same
  // unfocused Theme::input fill, border and text. Focused border and placeholder ink are not
  // exported and retain the fixture placeholders. Rounded/square borders consume layout space;
  // the chamfer outline is painted over the field and does not add a layout border.
  row('Input', 350, (c, on) => {
    c.resize(200, num('shape/control-height'));
    const shape = roleShape('input', c.width, c.height);
    paintShape(c, 'kit/select-bg', on ? 'color/primary' : 'kit/select-border', shape.cuts, shape.radius);
    const size = num('font/size/md');
    const label = text(on ? 'Typing' : 'Placeholder', size, on ? 'kit/select-fg' : 'color/text-muted');
    label.lineHeight = { unit: 'PIXELS', value: Math.round(size * 1.45) };
    c.appendChild(label);
    label.layoutPositioning = 'ABSOLUTE';
    label.x = num('space/sm') + (shape.cuts.some(x => x > 0) ? 0 : num('shape/border-width'));
    label.y = (c.height - label.height) / 2;
  });
  row('Tab', 420, (c, on) => {
    // Label-only primary tab at rest. 120px is this example width; gpui uses a minimum height
    // and spacing.md horizontal padding. A segmented strip shortens its tab by 6px.
    const tonal = num('look/tonal');
    const h = num('shape/control-height') - (num('look/segmented-tabs') ? 6 : 0);
    c.layoutMode = 'HORIZONTAL';
    c.counterAxisAlignItems = 'CENTER';
    c.resize(120, h);
    c.paddingLeft = c.paddingRight = num('space/md');
    const state = on ? 'selected' : 'idle';
    const label = upper(text('Tab', tonal ? 14 : num('font/size/md'), `tab/${state}-fg`));
    label.name = 'Label';
    if (tonal) label.lineHeight = { unit: 'PIXELS', value: 20 };
    c.appendChild(label);
    // Only the existing tonal top-edge marker is modelled. Presence is not alpha:
    // Some(transparent) background selects a shared fill, not a shared underline.
    // This decision is baked from the default mode; selected fills and outlines remain omitted.
    const selectedBg = num('tab/selected-has-bg');
    const selectedIndicator = num('tab/selected-has-indicator');
    const selectedOutline = num('tab/selected-outline');
    if ([selectedBg, selectedIndicator, selectedOutline].some(x => typeof x !== 'boolean'))
      throw new Error('tab presence and outline tokens must be boolean');
    if (tonal && on && !selectedBg && selectedIndicator && !selectedOutline) {
      const ind = figma.createRectangle();
      ind.name = 'Indicator';
      ind.resize(120, Math.max(3, num('shape/border-width')));
      ind.topLeftRadius = ind.topRightRadius = ind.height;
      ind.bottomLeftRadius = ind.bottomRightRadius = 0;
      bindFill(ind, 'tab/selected-indicator');
      c.appendChild(ind);
      ind.layoutPositioning = 'ABSOLUTE';
      ind.x = 0;
      ind.y = h - ind.height;
    }
  });

  // --- Feedback and data: Badge, Alert, Chip, the same recipes as gpui (`badge`, `alert`, `chip` in
  // dodai-core `component.rs`): the Badge takes its fill, ink and outline from `kit/count-<tone>-*`
  // (`Theme::badge`), the Alert tint at 12% with a tone outline, the Chip its `kit/chip-<state>-*` colours
  // (`Theme::chip`) and its gpui height, hug and shape.
  const feedback = figma.createPage();
  feedback.name = `${label} / Feedback`;
  figma.currentPage = feedback;
  const ground = figma.createRectangle();
  ground.name = 'Ground';
  ground.resize(640, 1020);
  ground.x = -60;
  ground.y = -40;
  bindFill(ground, 'color/background');
  feedback.appendChild(ground);
  const toneRoles = [['info', 'Info'], ['success', 'Success'], ['warning', 'Warning'], ['danger', 'Danger']];
  const tint = (node, role) => {
    bindFill(node, `color/${role}`);
    node.fills = node.fills.map((p) => ({ ...p, opacity: 0.12 }));
  };
  const fmk = (name, w, h, x, y) => {
    const c = figma.createComponent();
    c.name = name;
    c.resize(w, h);
    c.x = x;
    c.y = y;
    c.fills = [];
    feedback.appendChild(c);
    return c;
  };
  // gpui `Badge` (`badge_style` = `Theme::badge`, the same colours `Kit::Count` exports): the fill, the label
  // ink and the outline are `kit/count-<tone>-{bg,fg,border}`. The shape is the flat one. Glow is not exported.
  const badges = toneRoles.map(([role, title], i) => {
    const c = fmk(`Tone=${title}`, sz('badge-min'), sz('badge-min'), i * 80, 0);
    c.layoutMode = 'HORIZONTAL';
    c.counterAxisAlignItems = 'CENTER';
    c.primaryAxisAlignItems = 'CENTER';
    // gpui: `min_w(badge_min)` and `px(chip_pad)` around the label, so the width hugs the text.
    c.layoutSizingHorizontal = 'HUG';
    c.minWidth = sz('badge-min');
    c.layoutSizingVertical = 'FIXED';
    c.paddingLeft = c.paddingRight = sz('chip-pad');
    c.appendChild(text('12', num('font/size/xs'), `kit/count-${role}-fg`));
    const s = flatShape(c.width, c.height);
    paintShape(c, `kit/count-${role}-bg`, `kit/count-${role}-border`, s.cuts, s.radius);
    return c;
  });
  const badgeSet = figma.combineAsVariants(badges, feedback);
  badgeSet.name = 'Badge';
  const alerts = toneRoles.map(([role, title], i) => {
    const c = fmk(`Tone=${title}`, 320, 56, 0, 80 + i * 80);
    c.layoutMode = 'HORIZONTAL';
    // gpui `Alert::build`: `.gap(spacing.md)`, `.px(spacing.md)`, `.py(spacing.sm + 2)`, `items_start`,
    // and no fixed height (the alert hugs its text).
    c.itemSpacing = num('space/md');
    c.paddingLeft = c.paddingRight = num('space/md');
    c.paddingTop = c.paddingBottom = num('space/sm') + 2;
    c.counterAxisAlignItems = 'MIN';
    // The 320 px column is the fixture's width (gpui's alert is `w_full` in its column); the width
    // must be pinned, or auto layout shrinks the alert to its text.
    c.layoutSizingHorizontal = 'FIXED';
    c.resize(320, 56);
    c.layoutSizingVertical = 'HUG';
    bind(c, 'cornerRadius', 'shape/radius');
    tint(c, role);
    bindStroke(c, `color/${role}`);
    // gpui: a `flex_none` box of `icon_sm + spacing.half()` holds the icon at its start.
    const iconBox = figma.createFrame();
    iconBox.name = 'Icon';
    iconBox.fills = [];
    iconBox.clipsContent = false;
    iconBox.resize(sz('icon-sm') + num('space/xs') / 2, sz('icon-sm'));
    iconBox.appendChild(ico(['info', 'check', 'warning', 'close'][i], sz('icon-sm'), `color/${role}`));
    c.appendChild(iconBox);
    const col = figma.createFrame();
    col.layoutMode = 'VERTICAL';
    col.fills = [];
    col.appendChild(upper(text(`${title} title`, num('font/size/md'), `kit/alert-${role}-fg`)));
    // gpui: the message is `size_sm` in the alert's own foreground (`Theme::alert(..).foreground`,
    // exported as `kit/alert-<tone>-fg`) at 0.85 opacity.
    const message = text('Message body', num('font/size/sm'), `kit/alert-${role}-fg`);
    message.opacity = 0.85;
    col.appendChild(message);
    c.appendChild(col);
    return c;
  });
  const alertSet = figma.combineAsVariants(alerts, feedback);
  alertSet.name = 'Alert';
  alertSet.y = 80;
  const chips = [false, true].map((on, i) => {
    const state = on ? 'on' : 'off';
    const tonal = num('look/tonal');
    // gpui `Chip::build`: the height is `t.scale(Scale::Dense)` (control height × 0.7, dodai-core `tokens.rs`),
    // or 32 px in tonal designs. The width hugs the label with `spacing.md` on each side and `spacing.sm`
    // between parts; nothing is drawn above or below the label.
    const h = tonal ? 32 : num('shape/control-height') * 0.7;
    const c = fmk(`Selected=${on ? 'true' : 'false'}`, 96, h, i * 120, 0);
    c.layoutMode = 'HORIZONTAL';
    c.counterAxisAlignItems = 'CENTER';
    c.primaryAxisAlignItems = 'CENTER';
    c.layoutSizingHorizontal = 'HUG';
    c.layoutSizingVertical = 'FIXED';
    c.itemSpacing = num('space/sm');
    c.paddingLeft = c.paddingRight = num('space/md');
    c.paddingTop = c.paddingBottom = 0;
    // gpui's label is `size_sm` with the default line height (phi, as every gpui text). The tonal designs
    // use the `LabelLarge` style of `material/spec.rs` `type_style`: 14 px, 20 px line, 0.1 px tracking (its
    // weight 500 is not drawn, since no medium face is loaded).
    const label = upper(text('Filter', tonal ? 14 : num('font/size/sm'), `kit/chip-${state}-fg`));
    if (tonal) {
      label.lineHeight = { unit: 'PIXELS', value: 20 };
      label.letterSpacing = { unit: 'PIXELS', value: 0.1 };
    } else {
      label.lineHeight = { unit: 'PERCENT', value: (1 + Math.sqrt(5)) * 50 };
    }
    c.appendChild(label);
    // Colours at rest: `Kit::Chip{selected}` (`kit/chip-<state>-*`), see `Theme::chip`.
    const s = tonal ? roleShape('chip', c.width, c.height) : flatShape(c.width, c.height);
    paintShape(c, `kit/chip-${state}-bg`, `kit/chip-${state}-border`, s.cuts, s.radius);
    return c;
  });
  const chipSet = figma.combineAsVariants(chips, feedback);
  chipSet.name = 'Chip';
  chipSet.y = 420;
  parts2.push('Badge', 'Alert', 'Chip');

  // Card, Avatar, Snackbar, Dialog: gpui `card`, `snackbar`, `dialog` recipes and the Avatar tile.
  const cards = ['Elevated', 'Filled', 'Outlined'].map((variant, i) => {
    const c = fmk(`Variant=${variant}`, 160, 96, i * 180, 0);
    c.layoutMode = 'VERTICAL';
    c.itemSpacing = num('space/sm');
    c.paddingLeft = c.paddingRight = c.paddingTop = c.paddingBottom = num('space/lg');
    c.layoutSizingHorizontal = 'FIXED';
    c.layoutSizingVertical = 'HUG';
    // Card uses the flat Shape directly, not the pill from round_shape or a role shape.
    // Its headline uses panel(false).title (not exported); color/text is a placeholder.
    const headline = upper(text('Title', num('font/size/lg'), 'color/text'));
    const supporting = text('Supporting text', num('font/size/sm'), 'color/text-muted');
    for (const t of [headline, supporting]) {
      t.lineHeight = { unit: 'PERCENT', value: (1 + Math.sqrt(5)) * 50 };
      c.appendChild(t);
    }
    const chamfer = num('shape/chamfer');
    const bits = String(num('shape/chamfered-corners'));
    const cut = Math.min(chamfer, Math.min(c.width, c.height) / 3);
    const cuts = [0, 1, 2, 3].map((n) => bits[n] === '1' ? cut : 0);
    const token = `kit/card-${variant.toLowerCase()}`;
    paintShape(c, `${token}-bg`, `${token}-border`, cuts, num('shape/radius'));
    return c;
  });
  const cardSet = figma.combineAsVariants(cards, feedback);
  cardSet.name = 'Card';
  cardSet.y = 500;
  // gpui `Avatar::build` (default: not solid, the brand tone): the tile is `palette.primary` at 0.2 opacity,
  // outlined in primary at `shape/border-width`, its initials in primary at `size × 0.38` and uppercased
  // (`to_uppercase`, not `uppercase_labels`). The shape is `round_shape(&t.shape, size)` (`flatShape`): a circle
  // on rounded designs, square on Swiss, a cut on Cyberpunk. The status dot is `round_shape(status_dot)`, filled
  // with the tone (success), outlined in `palette.surface` and hung half a `spacing.xs` outside the tile.
  const avatars = [false, true].map((status, i) => {
    const d = 36;
    const c = fmk(`Status=${status ? 'on' : 'off'}`, d, d, i * 60, 0);
    // The dot hangs outside the tile, as gpui's `right(-xs/2)` does, so the component must not clip it.
    c.clipsContent = false;
    const ini = text('AB', d * 0.38, 'color/primary');
    c.appendChild(ini);
    ini.x = (d - ini.width) / 2;
    ini.y = (d - ini.height) / 2;
    const tile = flatShape(d, d);
    paintShape(c, 'color/primary', 'color/primary', tile.cuts, tile.radius, 0.2);
    if (status) {
      const s = sz('status-dot');
      const dot = figma.createFrame();
      dot.name = 'Status';
      dot.resize(s, s);
      dot.fills = [];
      c.appendChild(dot);
      dot.x = d - s + num('space/xs') / 2;
      dot.y = d - s + num('space/xs') / 2;
      const shape = flatShape(s, s);
      paintShape(dot, 'color/success', 'color/surface', shape.cuts, shape.radius);
    }
    return c;
  });
  const avatarSet = figma.combineAsVariants(avatars, feedback);
  avatarSet.name = 'Avatar';
  avatarSet.y = 630;
  // Snackbar::build uses a content-sized flex row, with the Snackbar role and Theme::snackbar paint.
  // Its stroke width comes from the *Secondary button* style before the Snackbar border replaces it.
  // Exported transparent idle borders represent no stroke in these designs (see docs for this limit).
  const snack = fmk('Snackbar', 320, 48, 0, 700);
  snack.layoutMode = 'HORIZONTAL';
  snack.layoutSizingHorizontal = snack.layoutSizingVertical = 'HUG';
  snack.counterAxisAlignItems = 'CENTER';
  // OpenPencil drops itemSpacing with SPACE_BETWEEN on a HUG row. MIN retains the gpui gap at
  // the content-sized width; there is no extra space here for justify_between to distribute.
  snack.primaryAxisAlignItems = 'MIN';
  snack.itemSpacing = num('space/lg');
  const snackBorder = hasOutline('kit/snackbar-border') && hasOutline('button/secondary-idle-border');
  const snackCut = roleShape('snackbar', 320, 48).cuts.some(cut => cut > 0);
  // Rounded/square gpui borders take layout space; chamfer outlines are canvas-painted.
  const snackInset = snackBorder && !snackCut ? num('shape/border-width') : 0;
  snack.paddingLeft = snack.paddingRight = num('space/lg') + snackInset;
  snack.paddingTop = snack.paddingBottom = num('space/sm') + snackInset;
  const snackText = text('Message sent', num('font/size/md'), 'kit/snackbar-fg');
  snackText.lineHeight = { unit: 'PERCENT', value: (1 + Math.sqrt(5)) * 50 };
  snack.appendChild(snackText);
  const snackAction = figma.createFrame();
  snackAction.name = 'Action';
  snackAction.fills = [];
  snackAction.layoutMode = 'HORIZONTAL';
  snackAction.layoutSizingHorizontal = snackAction.layoutSizingVertical = 'HUG';
  snackAction.paddingLeft = snackAction.paddingRight = num('space/sm');
  const actionText = text('UNDO', num('font/size/md'), 'color/primary');
  actionText.lineHeight = { unit: 'PERCENT', value: (1 + Math.sqrt(5)) * 50 };
  snackAction.appendChild(actionText);
  snack.appendChild(snackAction);
  const snackShape = roleShape('snackbar', snack.width, snack.height);
  paintShape(snack, 'kit/snackbar-bg', snackBorder ? 'kit/snackbar-border' : null, snackShape.cuts, snackShape.radius);
  // DialogCard::new defaults to 420 px, independent of the exported showcase dialog-width.
  // The dialog/scrim paints are not exported; keep the existing surface/strong-border placeholders.
  // This fixture represents a standalone card, not the full-window scrim or a particular Button.
  const dlg = fmk('Dialog', 420, 140, 0, 780);
  dlg.layoutMode = 'VERTICAL';
  dlg.layoutSizingHorizontal = 'FIXED';
  dlg.layoutSizingVertical = 'HUG';
  dlg.itemSpacing = num('space/md');
  dlg.paddingLeft = dlg.paddingRight = dlg.paddingTop = dlg.paddingBottom = num('space/lg');
  const dlgTonal = num('look/tonal');
  const dlgTitle = upper(text('Dialog title', dlgTonal ? 24 : num('font/size/lg'), 'color/text'));
  if (dlgTonal) dlgTitle.lineHeight = { unit: 'PIXELS', value: 32 }; // M3 HeadlineSmall
  dlg.appendChild(dlgTitle);
  const dlgBody = figma.createFrame();
  dlgBody.name = 'Body';
  dlgBody.fills = [];
  dlgBody.layoutMode = 'VERTICAL';
  dlgBody.itemSpacing = num('space/sm');
  dlgBody.layoutSizingVertical = 'HUG';
  dlg.appendChild(dlgBody);
  dlgBody.layoutSizingHorizontal = 'FILL';
  const dlgBodyText = text('Dialog body text explaining the choice.', dlgTonal ? 14 : num('font/size/md'), dlgTonal ? 'color/on-surface-variant' : 'color/text-muted');
  if (dlgTonal) dlgBodyText.lineHeight = { unit: 'PIXELS', value: 20 }; // M3 BodyMedium
  dlgBody.appendChild(dlgBodyText);
  const acts = figma.createFrame();
  acts.name = 'Actions';
  acts.layoutMode = 'HORIZONTAL';
  acts.primaryAxisAlignItems = 'MAX';
  acts.itemSpacing = num('space/sm');
  acts.fills = [];
  acts.layoutSizingVertical = 'HUG';
  dlg.appendChild(acts);
  acts.layoutSizingHorizontal = 'FILL';
  acts.appendChild(text('Cancel', dlgTonal ? 14 : num('font/size/md'), 'color/text-muted'));
  acts.appendChild(text('Confirm', dlgTonal ? 14 : num('font/size/md'), 'color/primary'));
  const dlgShape = roleShape('dialog', dlg.width, dlg.height);
  paintShape(dlg, 'color/surface', 'color/border-strong', dlgShape.cuts, dlgShape.radius);
  parts2.push('Card', 'Avatar', 'Snackbar', 'Dialog');

  // --- Components: the rest of the showcase's inputs, navigation, data display and overlays, each
  // built from the same role/size/shape variables as the gpui widgets (frames, not variants).
  const kit = figma.createPage();
  kit.name = `${label} / Components`;
  figma.currentPage = kit;
  const bg0 = figma.createRectangle();
  bg0.name = 'Ground';
  bg0.resize(1320, 2400);
  bg0.x = -60;
  bg0.y = -60;
  bindFill(bg0, 'color/background');
  kit.appendChild(bg0);
  let kx = 0, ky = 0, krow = 0, kcount = 0;
  const put = (name, node) => {
    cover(name);
    node.name = name;
    kit.appendChild(node);
    if (kx > 0 && kx + node.width > 1200) { kx = 0; ky += krow + 56; krow = 0; }
    node.x = kx;
    node.y = ky + 18;
    const cap = text(name, 11, 'color/text-muted');
    kit.appendChild(cap);
    cap.x = kx;
    cap.y = ky;
    kx += Math.max(node.width, cap.width) + 40;
    krow = Math.max(krow, node.height + 18);
    kcount += 1;
    return node;
  };
  // A frame: dir H/V, hugging its children, with optional fill/stroke/radius/padding/gap.
  // A role's four corner tokens (`shape/<role>-corner-*`) drawn on frame `f`: a cut or scoop
  // becomes one vector polygon behind the content (plus scanlines where the design has them),
  // a round or square corner sets the frame's own radius.
  const shapeFrame = (f, role, fill, stroke, sw, overrideCorners = null) => {
    const corners = overrideCorners ?? ['tl', 'tr', 'br', 'bl'].map((q) => {
      const [kind, size] = String(num(`shape/${role}-corner-${q}`)).split(':');
      return { kind, r: Number(size) || 0 };
    });
    if (!corners.some((c) => c.kind === 'cut' || c.kind === 'scoop')) {
      if (corners.every((c) => c.kind === 'square')) f.cornerRadius = 0;
      else if (corners[0].kind === 'round') f.cornerRadius = corners[0].r;
      return;
    }
      const [w, h] = [f.width, f.height];
      const [tl, tr, br, bl] = corners.map((c) => ({ ...c, r: Math.min(c.r, w / 2, h / 2) }));
      const K = 0.5523;
      // One corner from point a to point b around the corner point `at`: a cut is a straight
      // chord, a round an outward arc, a scoop an inward arc.
      const turn = (c, a, at, b) => {
        if (c.kind === 'cut') return ` L ${b[0]} ${b[1]}`;
        const k = c.kind === 'scoop' ? 1 - K : K;
        const m = (p0, p1) => [p0[0] + (p1[0] - p0[0]) * k, p0[1] + (p1[1] - p0[1]) * k];
        const c1 = c.kind === 'scoop' ? m(a, [b[0], a[1]]) : m(a, at);
        const c2 = c.kind === 'scoop' ? m(b, [a[0], b[1]]) : m(b, at);
        return ` C ${c1[0]} ${c1[1]} ${c2[0]} ${c2[1]} ${b[0]} ${b[1]}`;
      };
      const d = `M ${tl.r} 0 L ${w - tr.r} 0` + turn(tr, [w - tr.r, 0], [w, 0], [w, tr.r])
        + ` L ${w} ${h - br.r}` + turn(br, [w, h - br.r], [w, h], [w - br.r, h])
        + ` L ${bl.r} ${h}` + turn(bl, [bl.r, h], [0, h], [0, h - bl.r])
        + ` L 0 ${tl.r}` + turn(tl, [0, tl.r], [0, 0], [tl.r, 0]) + ' Z';
      const poly = figma.createVector();
      poly.vectorPaths = [{ windingRule: 'NONZERO', data: d }];
      poly.fills = []; poly.strokes = [];
      if (fill) bindFill(poly, fill);
      if (stroke) { bindStroke(poly, stroke); poly.strokeWeight = sw || 1; }
      f.fills = []; f.strokes = []; f.cornerRadius = 0;
      f.insertChild(0, poly);
      poly.layoutPositioning = 'ABSOLUTE';
      poly.x = 0; poly.y = 0;
      if (v('effect/scanlines').valuesByMode[collection.defaultModeId] === 'on') {
        // Scanline bars every 3px over the fill, as the toolkits draw them.
        for (let y = 1; y < h; y += 3) {
          const l = figma.createRectangle(); l.resize(w, 1); bindFill(l, 'color/background'); l.opacity = 0.08;
          f.insertChild(1, l); l.layoutPositioning = 'ABSOLUTE'; l.x = 0; l.y = y;
        }
      }
  };
  // Button::build uses role_shape(Button) for every design. Draw the final hug width, not a
  // stale pre-layout path. Bind even a transparent outline so every state keeps its token identity.
  for (const c of set.children) {
    const [, variant, state] = c.name.match(/Variant=(.*), State=(.*)/);
    const bg = `button/${variant}-${state}-bg`, edge = `button/${variant}-${state}-border`;
    const shape = roleShape('button', c.width, c.height);
    paintShape(c, bg, edge, shape.cuts, shape.radius);
    const painted = shape.cuts.some(x => x > 0) ? c.children.find(n => n.type === 'VECTOR') : c;
    if (!hasOutline(edge)) { bindStroke(painted, edge); painted.strokeWeight = 0; painted.strokeAlign = 'INSIDE'; }
  }
  const box = (o = {}, ...kids) => {
    const f = figma.createFrame();
    f.layoutMode = o.dir === 'V' ? 'VERTICAL' : 'HORIZONTAL';
    f.primaryAxisSizingMode = 'AUTO';
    f.counterAxisSizingMode = 'AUTO';
    f.counterAxisAlignItems = o.align || 'CENTER';
    if (o.main) f.primaryAxisAlignItems = o.main;
    f.itemSpacing = o.gap ?? 8;
    const [px = 0, py = px] = o.pad || [];
    f.paddingLeft = f.paddingRight = px;
    f.paddingTop = f.paddingBottom = py;
    f.fills = [];
    if (o.fill) bindFill(f, o.fill);
    if (o.stroke) { bindStroke(f, o.stroke); f.strokeWeight = o.sw || 1; }
    if (o.round === true) bind(f, 'cornerRadius', 'shape/radius');
    // A literal pill only exists in designs with round corners (Dodai, Material 3, Neo-Brutalism);
    // Cyberpunk's radius is 0, so its pills are square.
    else if (typeof o.round === 'number') f.cornerRadius = num('shape/radius') === 0 ? 0 : o.round;
    if (o.w) { f.resize(o.w, f.height); f.counterAxisSizingMode = o.dir === 'V' ? 'FIXED' : 'AUTO'; if (o.dir !== 'V') f.primaryAxisSizingMode = 'FIXED'; }
    if (o.h) { f.resize(f.width, o.h); if (o.dir === 'V') f.primaryAxisSizingMode = 'FIXED'; else f.counterAxisSizingMode = 'FIXED'; }
    for (const k of kids) f.appendChild(k);
    // A design whose spec cuts this role's corners (Cyberpunk, Neo-Brutalism) draws the shape
    // as a polygon behind the content, from the exported `shape/<role>-cut*` tokens.
    if (o.cut) shapeFrame(f, o.cut, o.fill, o.stroke, o.sw);
    return f;
  };
  const T = (s, size = 14, fill = 'color/text') => text(s, size, fill);
  const themedFont = (node, role) => {
    if (sys === FONT_SYSTEM) node.fontName = selectedFonts[role];
    return node;
  };
  // gpui's default TextStyle line height is phi() relative to the font size.
  const gpuiLine = (node) => {
    node.lineHeight = { unit: 'PERCENT', value: (1 + Math.sqrt(5)) * 50 };
    return node;
  };
  const dot = (d, fill, stroke) => { const e = figma.createEllipse(); e.resize(d, d); bindFill(e, fill); if (stroke) bindStroke(e, stroke); return e; };
  // A progress track in the design's own track, fill and outline colours: the fill sits inside the
  // outline, like the toolkits draw it (Neo-Brutalism's thick black outline, Material's none).
  const progressTrack = (w, filled) => {
    // gpui's default tonal indicator uses the fixed M3 default weight, gap and stop dot.
    if (num('look/tonal')) {
      const h = 4, gap = 4, stop = 4;
      const track = box({ w, h, gap: 0 });
      const active = bar(filled, h, 'kit/progress-fill');
      track.appendChild(active); active.layoutPositioning = 'ABSOLUTE'; active.x = 0; active.y = 0;
      const remainder = bar(w - filled - gap, h, 'kit/progress-track');
      track.appendChild(remainder); remainder.layoutPositioning = 'ABSOLUTE'; remainder.x = filled + gap; remainder.y = 0;
      const end = bar(stop, stop, 'kit/progress-fill');
      track.appendChild(end); end.layoutPositioning = 'ABSOLUTE'; end.x = w - stop; end.y = 0;
      return track;
    }
    const th = sz('bar-thickness');
    // gpui's classic cut-corner bar fills the full track height; its separators start at
    // exact segment boundaries and cover the track as well as the filled region.
    if (num('look/cut-corners') && !num('look/tonal')) {
      const track = box({ w, h: th, gap: 0, fill: 'kit/progress-track', stroke: 'kit/progress-border', sw: num('shape/border-width'), cut: 'button' });
      const fill = box({ w: filled, h: th, gap: 0, fill: 'kit/progress-fill', cut: 'button' });
      track.appendChild(fill); fill.layoutPositioning = 'ABSOLUTE'; fill.x = 0; fill.y = 0;
      const segments = num('look/progress-segments');
      for (let i = 1; i < segments; i++) {
        const gap = bar(3, th, 'kit/progress-track', 0);
        track.appendChild(gap); gap.layoutPositioning = 'ABSOLUTE'; gap.x = w * i / segments; gap.y = 0;
      }
      return track;
    }
    const bw = Math.min(num('shape/border-width'), th / 3);
    const track = box({ w, h: th, pad: [bw, bw], gap: 0, align: 'MIN', fill: 'kit/progress-track', stroke: 'kit/progress-border', sw: bw || 1, round: 999 });
    if (bw === 0) track.strokes = [];
    track.appendChild(bar(filled - 2 * bw, th - 2 * bw, 'kit/progress-fill'));
    // A HUD design (Cyberpunk) cuts the bar into segments with thin gaps in the track colour.
    const segs = (() => { try { return num('look/progress-segments'); } catch (e) { return 0; } })();
    for (let i = 1; i < segs; i++) {
      const gap = bar(3, th - 2 * bw, 'kit/progress-track', 0);
      track.appendChild(gap); gap.layoutPositioning = 'ABSOLUTE'; gap.x = bw + (w - 2 * bw) * i / segs - 1.5; gap.y = bw;
    }
    return track;
  };
  const bar = (w, h, fill, r = h / 2) => { const e = figma.createRectangle(); e.resize(w, h); e.cornerRadius = r; bindFill(e, fill); return e; };
  const field = (s, w = 200, muted = true, o = {}) => box({ w, h: num('shape/control-height'), pad: [12, 0], fill: 'color/surface', stroke: 'color/outline', round: true, gap: 8, ...o }, T(s, 14, muted ? 'color/text-muted' : 'color/text'));
  const ch = (s = 'v') => ico(s === '^' ? 'chevron_up' : 'chevron_down', 16, 'color/text-muted');
  const ctrl = num('shape/control-height');
  const tonalLook = (() => { try { return !!num('look/tonal'); } catch (e) { return false; } })();
  // Inter has no ▾ ⌕ ⋮ ☰ ⌂ ≡, so the icons the spec needs are drawn or spelled with glyphs it has.
  const ring = (d = 14, fill = 'color/text-muted') => { const e = figma.createEllipse(); e.resize(d, d); e.fills = []; bindStroke(e, fill); e.strokeWeight = 2; return e; };
  const burger = (fill = 'color/text') => ico('menu', 20, fill);

  // Explicit uncropped primary text Buttons: metrics resolve from Theme::control_metrics.
  // Border layout insets are inferred; sizes are baked from the default token mode.
  put('Button / explicit sizes', box({ dir: 'V', align: 'MIN', gap: num('space/sm') }, ...['xs', 'sm', 'md', 'lg', 'xl'].map(size => {
    const h = num(`size/control-${size}-height`), pad = num(`size/control-${size}-padding`);
    const label = upper(gpuiLine(themedFont(T('Button', num(`size/control-${size}-text-size`), 'button/primary-idle-fg'), 'body')));
    label.name = 'Button label';
    const c = box({ h, pad: [pad, 0], gap: 0, main: 'CENTER' }, label);
    c.name = `Button ${size}`;
    const shape = roleShape('button', c.width, h), edge = 'button/primary-idle-border';
    const cut = shape.cuts.some(x => x > 0);
    const inset = hasOutline(edge) && !cut ? num('shape/border-width') : 0;
    c.paddingLeft = c.paddingRight = pad + inset;
    // Calculate cut geometry after the final hug width, as in the Button state matrix.
    const finalShape = roleShape('button', c.width, h);
    paintShape(c, 'button/primary-idle-bg', edge, finalShape.cuts, finalShape.radius);
    const painted = cut ? c.children.find(n => n.type === 'VECTOR') : c;
    if (!hasOutline(edge)) { bindStroke(painted, edge); painted.strokeWeight = 0; painted.strokeAlign = 'INSIDE'; }
    return c;
  })));

  // Inputs
  // Unlabelled, empty single-line TextInput; 200 px is a preview choice. Placeholder ink uses
  // the resolved `kit/input-placeholder` paint. Border layout insets are inferred.
  put('TextInput', (() => {
    const node = box({ w: 200, h: ctrl, gap: 0 });
    const shape = roleShape('input', node.width, node.height);
    paintShape(node, 'kit/select-bg', 'kit/select-border', shape.cuts, shape.radius);
    const size = num('font/size/md');
    const label = themedFont(T('Placeholder', size, 'kit/input-placeholder'), 'body'); label.name = 'Placeholder';
    label.lineHeight = { unit: 'PIXELS', value: Math.round(size * 1.45) };
    node.appendChild(label); label.layoutPositioning = 'ABSOLUTE';
    label.x = num('space/sm') + (shape.cuts.some(x => x > 0) ? 0 : num('shape/border-width'));
    label.y = (ctrl - label.height) / 2;
    return node;
  })());
  // Unselected, closed Select: gpui shares the Input role and unfocused input paint, but
  // uses text-disabled for the placeholder and text-muted for the chevron. The 200px width
  // is an example; the source uses w_full and min_h. Rounded borders consume layout space,
  // whereas chamfer outlines paint over the contents (the offsets are source-inferred).
  put('Select', (() => {
    const field = box({ w: 200, h: ctrl });
    const shape = roleShape('input', field.width, field.height);
    paintShape(field, 'kit/select-bg', 'kit/select-border', shape.cuts, shape.radius);
    const inset = shape.cuts.some(x => x > 0) ? 0 : num('shape/border-width');
    const placeholder = gpuiLine(T('Choose…', num('font/size/md'), 'color/text-disabled'));
    placeholder.name = 'Placeholder';
    field.appendChild(placeholder); placeholder.layoutPositioning = 'ABSOLUTE';
    placeholder.x = num('space/sm') + inset;
    placeholder.y = (ctrl - placeholder.height) / 2;
    const arrow = ico('chevron_down', sz('icon-sm'), 'color/text-muted');
    arrow.name = 'Chevron';
    field.appendChild(arrow); arrow.layoutPositioning = 'ABSOLUTE';
    arrow.x = field.width - num('space/sm') - inset - arrow.width;
    arrow.y = (ctrl - arrow.height) / 2;
    return field;
  })());
  // Closed Combobox is exactly the supplied TextInput: it does not draw a chevron.
  const restTextField = (w, h, content, floating = false) => {
    const node = box({ w, h });
    const shape = roleShape('input', w, h);
    paintShape(node, 'kit/select-bg', 'kit/select-border', shape.cuts, shape.radius);
    const label = themedFont(T(content, num('font/size/md'), floating ? 'color/text-muted' : 'kit/select-fg'), 'body');
    label.name = 'Field text';
    const line = Math.round(num('font/size/md') * 1.45);
    label.lineHeight = { unit: 'PIXELS', value: floating ? Math.round(num('font/size/md') * 1.4) : line };
    node.appendChild(label); label.layoutPositioning = 'ABSOLUTE';
    const inset = shape.cuts.some(x => x > 0) ? 0 : num('shape/border-width');
    label.x = num('space/sm') + inset;
    label.y = floating ? (h - line) / 2 + inset : (h - label.height) / 2;
    return node;
  };
  put('Combobox', restTextField(200, ctrl, 'Typ'));
  // A design with thick outlines and no cut corners (Neo-Brutalism) draws the button as its outline variant.
  const outlined = num('shape/border-width') >= 2 && num('shape/chamfer') === 0;
  // NumberStepper: separate square Outline IconButtons around a Wide display. Panel border and
  // tonal IconButton paints are unexported: the generic outlines here remain placeholders.
  put('NumberStepper', (() => {
    const button = (name, glyph) => {
      const label = gpuiLine(themedFont(T(glyph, num('font/size/lg'), 'color/text'), 'body')); label.name = 'Stepper glyph';
      const n = box({ w: ctrl, h: ctrl, main: 'CENTER', gap: 0, stroke: 'color/border', sw: num('shape/border-width'), round: true }, label);
      n.name = name; return n;
    };
    const label = gpuiLine(themedFont(T('3', num('font/size/md'), 'color/text'), 'mono')); label.name = 'Stepper value';
    const display = box({ w: ctrl * 1.6, h: ctrl, main: 'CENTER', gap: 0, stroke: 'color/border', sw: num('shape/border-width'), round: true }, label);
    display.name = 'Stepper display';
    return box({ gap: num('space/xs') }, button('Decrement', '−'), display, button('Increment', '+'));
  })());
  // Enabled, unfocused OtpInput with a partial value. Focused ink is not exported.
  put('OtpInput', box({ gap: num('space/sm') }, ...[0, 1, 2, 3].map((i) => {
    const w = ctrl * 1.05, h = ctrl * 1.3;
    const cell = box({ w, h, main: 'CENTER', gap: 0 });
    cell.name = 'Cell';
    if (i < 2) cell.appendChild(gpuiLine(themedFont(T(String(i + 4), num('font/size/xl'), 'color/text'), 'display')));
    const shape = roleShape('input', w, h);
    paintShape(cell, 'kit/select-bg', 'kit/select-border', shape.cuts, shape.radius);
    return cell;
  })));
  // Three whole stars in an enabled Rating. The icon-pack star is only an approximation:
  // gpui requests filled vs outlined variants, while this SVG helper chooses one pack glyph.
  put('Rating', box({ gap: num('space/xs') / 2 }, ...[1, 1, 1, 0, 0].map((on) => {
    const star = ico('star', num('font/size/xl'), on ? 'color/primary' : 'color/border-strong');
    star.name = 'Star'; return star;
  })));

  // SearchBar uses the flat shape, except the tonal default which is a borderless pill.
  // Its placeholder ink is unexported and the search glyph is an icon approximation.
  put('SearchBar', (() => {
    const w = 280, node = box({ w, h: ctrl });
    const shape = tonalLook ? { cuts: [0, 0, 0, 0], radius: ctrl / 2 } : flatShape(w, ctrl);
    if (!tonalLook && !shape.cuts.some(x => x > 0)) shape.radius = num('shape/radius');
    paintShape(node, tonalLook ? 'color/surface-container-high' : 'kit/select-bg', tonalLook ? null : 'kit/select-border', shape.cuts, shape.radius);
    const inset = tonalLook || shape.cuts.some(x => x > 0) ? 0 : num('shape/border-width');
    const icon = ico('search', num('font/size/md') * 1.1, 'color/text-muted'); icon.name = 'Search glyph';
    node.appendChild(icon); icon.layoutPositioning = 'ABSOLUTE';
    icon.x = num('space/md') + inset; icon.y = (ctrl - icon.height) / 2;
    const label = gpuiLine(themedFont(T('Search', num('font/size/md'), 'color/text-muted'), 'body')); label.name = 'Search text';
    node.appendChild(label); label.layoutPositioning = 'ABSOLUTE';
    label.x = icon.x + icon.width + num('space/sm'); label.y = (ctrl - label.height) / 2;
    return node;
  })());
  // Empty labelled picker TextInputs show the resting label rather than the placeholder.
  // Their popup-scale width and floating-label height are source-derived.
  put('DateInput', restTextField(ctrl * 5.5, num('look/floating-label') ? 56 : ctrl, 'Date', true));
  put('TimeInput', restTextField(ctrl * 5.5, num('look/floating-label') ? 56 : ctrl, 'Time', true));
  // TagField default: two idle non-removable chips, with no optional trailing element.
  // 260 px is a preview choice. Border-layout insets and text metrics are not measured.
  put('TagField', (() => {
    const sm = num('space/sm'), md = num('space/md'), xs = num('space/xs');
    const tonal = !!num('look/tonal'), ch = tonal ? 32 : ctrl * 0.7;
    const chips = ['alpha', 'beta'].map(label => {
      const txt = upper(themedFont(T(label, tonal ? 14 : num('font/size/sm'), 'kit/chip-off-fg'), 'body'));
      if (tonal) { txt.lineHeight = { unit: 'PIXELS', value: 20 }; txt.letterSpacing = { unit: 'PIXELS', value: 0.1 }; }
      else gpuiLine(txt);
      txt.name = 'Tag label';
      const c = box({ h: ch, pad: [md, 0], gap: sm, main: 'CENTER' }, txt); c.name = 'Tag chip';
      const shape = tonal ? roleShape('chip', c.width, c.height) : flatShape(c.width, c.height);
      paintShape(c, 'kit/chip-off-bg', 'kit/chip-off-border', shape.cuts, shape.radius);
      return c;
    });
    const root = box({ w: 260, h: Math.max(ctrl, ch + 2 * sm), pad: [sm, sm], gap: xs }, ...chips);
    const shape = flatShape(root.width, root.height);
    paintShape(root, 'kit/select-bg', 'kit/select-border', shape.cuts, shape.radius);
    return root;
  })());
  // RangeSlider horizontal 0.2..0.7 example. Thumb paint is Theme::toggle, not exported;
  // primary is a placeholder. Rounded-track border inset and fill placement are inferred.
  put('RangeSlider', (() => {
    const w = 200, th = sz('slider-track'), kn = sz('slider-thumb');
    const g = box({ w, h: kn + 4, gap: 0 }); g.layoutMode = 'NONE';
    const part = (name, width, height, fill, border) => {
      const n = box({ w: width, h: height, gap: 0 }); n.name = name; n.layoutMode = 'NONE';
      const shape = flatShape(width, height); paintShape(n, fill, border, shape.cuts, shape.radius); return n;
    };
    const track = part('Range track', w, th, 'kit/progress-track', 'kit/progress-border');
    const fill = part('Range fill', w * 0.5, th, 'kit/progress-fill', null);
    g.appendChild(track); track.x = 0; track.y = (kn + 4 - th) / 2;
    g.appendChild(fill); fill.x = w * 0.2; fill.y = track.y;
    for (const [name, fraction] of [['Range low', 0.2], ['Range high', 0.7]]) {
      const thumb = part(name, kn, kn, 'color/primary', null);
      g.appendChild(thumb); thumb.x = (w - kn) * fraction; thumb.y = num('space/xs') / 2;
    }
    return g;
  })());
  // Default idle FileDropZone: transparent, content-hugging column with xl padding.
  // Border geometry stays schematic; glyph uses gpui text rather than an icon-pack SVG.
  put('FileDropZone', (() => {
    const glyph = gpuiLine(themedFont(T('⇪', num('font/size/xl') * 1.6, 'color/text-muted'), 'body')); glyph.name = 'Drop glyph';
    const title = gpuiLine(upper(themedFont(T('Drop files here', num('font/size/md'), 'color/text'), 'body'))); title.name = 'Drop title';
    const hint = gpuiLine(themedFont(T('or click to browse', num('font/size/sm'), 'color/text-muted'), 'body')); hint.name = 'Drop hint';
    return box({ dir: 'V', pad: [num('space/xl')], gap: num('space/xs'), stroke: 'color/border-strong', sw: num('shape/border-width'), round: true }, glyph, title, hint);
  })());
  // Hovered FileDropZone: primary outline and glyph; shape and hover glow remain schematic.
  put('FileDropZone / Hover', (() => {
    const glyph = gpuiLine(themedFont(T('⇪', num('font/size/xl') * 1.6, 'color/primary'), 'body')); glyph.name = 'Drop glyph';
    const title = gpuiLine(upper(themedFont(T('Drop files here', num('font/size/md'), 'color/text'), 'body'))); title.name = 'Drop title';
    const hint = gpuiLine(themedFont(T('or click to browse', num('font/size/sm'), 'color/text-muted'), 'body')); hint.name = 'Drop hint';
    return box({ dir: 'V', pad: [num('space/xl')], gap: num('space/xs'), stroke: 'color/primary', sw: num('shape/border-width'), round: true }, glyph, title, hint);
  })());
  // FormField supplies spacing and label/help only; the entered control is caller-supplied.
  const formLabel = gpuiLine(upper(themedFont(T('Label', num('font/size/sm'), 'color/text'), 'body')));
  formLabel.name = 'Form label';
  const formLabelRow = box({ gap: num('space/xs') / 2 }, formLabel); formLabelRow.name = 'Label row';
  const formInput = restTextField(220, ctrl, 'Value'); formInput.name = 'Form control';
  const formControls = box({ dir: 'V', align: 'MIN', gap: num('space/xs') }, formInput); formControls.name = 'Controls';
  const formHelp = gpuiLine(themedFont(T('Helper text', num('font/size/xs'), 'color/text-muted'), 'body'));
  formHelp.name = 'Form help';
  put('FormField', box({ dir: 'V', align: 'MIN', gap: num('space/xs') }, formLabelRow, formControls, formHelp));
  // Unselected ColorPicker: a Compact-scale flat-shaped swatch grid and the empty readout.
  put('ColorPicker', (() => {
    const side = ctrl * 0.8, xs = num('space/xs');
    const swatches = ['primary', 'secondary', 'tertiary', 'info', 'success', 'warning', 'danger'].map((r) => {
      const swatch = box({ w: side, h: side }); swatch.name = 'Swatch';
      const shape = flatShape(side, side);
      if (!shape.cuts.some(x => x > 0)) shape.radius = Math.min(num('shape/radius'), side / 2);
      paintShape(swatch, `color/${r}`, 'color/border', shape.cuts, shape.radius);
      return swatch;
    });
    const grid = box({ gap: xs }, ...swatches); grid.name = 'Swatch row';
    const readout = gpuiLine(themedFont(T('—', num('font/size/sm'), 'color/text-muted'), 'mono')); readout.name = 'Readout';
    return box({ dir: 'V', align: 'MIN', gap: num('space/sm') }, grid, readout);
  })());

  // Actions
  const tonal = !!num('look/tonal');
  // Default idle Ghost IconButton uses the Button recipe unless the tonal hook overrides it.
  // Material idle icon foreground is on-surface-variant; its transparent background is a placeholder.
  const iconInk = tonal ? 'color/on-surface-variant' : 'button/ghost-idle-fg';
  const iconButtonIcon = ico('heart', ctrl / 2, iconInk); iconButtonIcon.name = 'Icon';
  const iconButton = box({ w: ctrl, h: ctrl, main: 'CENTER', gap: 0 }, iconButtonIcon);
  const iconShape = roleShape('iconbutton', iconButton.width, iconButton.height);
  paintShape(iconButton, 'button/ghost-idle-bg', 'button/ghost-idle-border', iconShape.cuts, iconShape.radius);
  put('IconButton', iconButton);
  // Default regular Fab: side 56 in tonal recipes, otherwise 1.2 control heights.
  const fabSide = tonal ? 56 : ctrl * 1.2;
  const fabIconSize = tonal ? 24 : fabSide * 0.42;
  const fab = (label) => {
    const ink = label ? 'kit/fab-extended-fg' : 'kit/fab-fg';
    const bg = label ? 'kit/fab-extended-bg' : 'kit/fab-bg';
    const edge = label ? 'kit/fab-extended-border' : 'kit/fab-border';
    const icon = ico('plus', fabIconSize, ink); icon.name = 'Icon';
    const kids = label ? [icon, gpuiLine(upper(themedFont(T(label, num('font/size/md'), ink), 'body')))] : [icon];
    const frame = box(label ? { h: fabSide, gap: num('space/sm'), main: 'CENTER' } : { w: fabSide, h: fabSide, gap: 0, main: 'CENTER' }, ...kids);
    // Inferred: ordinary layout borders take space; chamfer outlines are painted over content.
    const cut = ['tl', 'tr', 'br', 'bl'].some(q => String(num('shape/fab-corner-' + q)).startsWith('cut:'));
    const inset = hasOutline(edge) && !cut ? num('shape/border-width') : 0;
    if (label) { frame.paddingLeft = num('space/md') + inset; frame.paddingRight = num('space/lg') + inset; }
    const shape = roleShape('fab', frame.width, frame.height);
    paintShape(frame, bg, edge, shape.cuts, shape.radius);
    return frame;
  };
  put('Fab', fab());
  put('ExtendedFab', fab('Create'));
  // SplitButton: closed, primary/idle. Lead padding and both half shapes are schematic;
  // the toggle is the source's fixed 48px Button with no horizontal padding.
  put('SplitButton', (() => {
    const label = gpuiLine(upper(themedFont(T('Save', num('font/size/md'), 'button/primary-idle-fg'), 'body'))); label.name = 'Split label';
    const lead = box({ h: ctrl, pad: [20, 0], gap: 0, main: 'CENTER', fill: 'button/primary-idle-bg' }, label); lead.name = 'Split lead';
    const arrow = ico('chevron_down', sz('icon-sm'), 'button/primary-idle-fg'); arrow.name = 'Split arrow';
    const toggle = box({ w: 48, h: ctrl, gap: 0, main: 'CENTER', fill: 'button/primary-idle-bg' }, arrow); toggle.name = 'Split toggle';
    return box({ gap: tonal ? 2 : 4 }, lead, toggle);
  })());
  const cutSeg = (() => { try { return !!num('look/cut-corners'); } catch (e) { return false; } })();
  // Cut shapes paint their border without taking layout space; ordinary GPUI borders do take it.
  const segInset = num('space/xs') / 2 + (cutSeg ? 0 : num('shape/border-width'));
  put('Segmented', outlined
    // Neo-Brutalism: a thick outlined strip, the chosen segment a primary block inside it.
    ? box({ gap: 0, pad: [2, 2], fill: 'color/background', stroke: 'color/border', sw: num('shape/border-width'), round: true }, ...['Day', 'Week', 'Month'].map((s, i) => box({ h: sz('segmented-height') - 8, pad: [16, 0], fill: i === 0 ? 'color/primary' : null, stroke: i === 0 ? 'color/border' : null, sw: 2, round: true }, T(s, 14, i === 0 ? 'color/on-primary' : 'color/text'))))
    : !tonal
    // Classic gpui: inset segments, travelling primary fill, no check or dividers.
    ? box({ gap: num('space/xs') / 2, pad: [segInset, segInset], fill: 'color/background', stroke: 'color/border-strong', sw: num('shape/border-width'), round: true, cut: cutSeg ? 'button' : undefined }, ...['Day', 'Week', 'Month'].map((s, i) => box({ h: ctrl - 6, pad: [num('space/md'), 0], fill: i === 0 ? 'color/primary' : null, round: true, cut: cutSeg && i === 0 ? 'button' : undefined }, upper(T(s, num('font/size/md'), i === 0 ? 'color/on-primary' : 'color/text-muted')))))
    // Tonal gpui: the first segment is chosen (a check before its label), thin dividers between segments.
    : box({ gap: 0, stroke: 'color/outline', round: 999 }, ...['Day', 'Week', 'Month'].flatMap((s, i) => [
      ...(i > 0 ? [bar(1, sz('segmented-height') - 2, 'color/outline')] : []),
      box({ h: sz('segmented-height'), pad: [12, 0], gap: 6, fill: i === 0 ? 'color/secondary-container' : null, round: 999 }, ...(i === 0 ? [ico('check', 18, 'color/on-secondary-container')] : []), T(s, 14, i === 0 ? 'color/on-secondary-container' : 'color/text'))])));
  // gpui `chrome.rs`: a bar of ghost-button titles, a footer strip with rules between items, labelled rows.
  // Idle Ghost trigger labels; 20px horizontal padding is a placeholder for unexported button_padding.
  put('MenuBar', box({ gap: num('space/xs') }, ...['File', 'Edit', 'View', 'Window', 'Help'].map((s) => {
    const label = upper(gpuiLine(themedFont(T(s, num('font/size/md'), 'button/ghost-idle-fg'), 'body'))); label.name = 'Menu title';
    const trigger = box({ h: ctrl, pad: [20, 0], gap: 0, main: 'CENTER', fill: 'button/ghost-idle-bg' }, label);
    trigger.name = 'Menu trigger';
    return trigger;
  })));
  // StatusBar is full width in gpui; 420 is the chosen preview width. Its rule is top-only.
  put('StatusBar', (() => {
    const w = 420, bw = num('shape/border-width'), font = num('font/size/sm');
    const group = (...labels) => box({ gap: num('space/md') },
      gpuiLine(T(labels[0], font, 'kit/status-bar-fg')),
      bar(bw, font, 'kit/status-bar-border', 0),
      gpuiLine(T(labels[1], font, 'kit/status-bar-fg')));
    const row = box({ w, pad: [num('kit/status-bar-pad-x'), num('kit/status-bar-pad-y')], fill: 'kit/status-bar-bg', main: 'SPACE_BETWEEN', gap: num('space/md') },
      group('Ready', 'Ln 12, Col 4'), group('UTF-8', 'Rust'));
    // Border consumes top layout space in gpui. The rule overlays that space in OpenPencil.
    row.paddingTop += bw;
    const rule = bar(w, bw, 'kit/status-bar-border', 0); rule.name = 'Top rule';
    row.appendChild(rule); rule.layoutPositioning = 'ABSOLUTE'; rule.x = rule.y = 0;
    return row;
  })());
  // PropertyGrid has no container paint in gpui. The example width is caller-supplied;
  // the default label share is 40% of the row content box, not the outer width.
  put('PropertyGrid', (() => {
    const w = 320, px = num('kit/property-grid-pad-x'), py = num('kit/property-grid-pad-y');
    const grid = box({ dir: 'V', align: 'MIN', w, gap: 0 });
    const rows = [['Name', 'Wall-01'], ['Layer', 'Structure'], ['Length', '4.20 m'], ['Height', '2.60 m']];
    rows.forEach(([label, value], i) => {
      const l = gpuiLine(T(label, num('font/size/sm'), 'color/text-muted')); l.name = 'Property label';
      const v = gpuiLine(T(value, num('font/size/sm'), 'kit/property-grid-fg')); v.name = 'Property value';
      const col = box({ w: (w - 2 * px) * 0.4, gap: 0 }, l); col.name = 'Label column';
      const content = box({ w, pad: [px, py], gap: num('space/md') }, col, v); content.name = 'Row content';
      const row = box({ dir: 'V', align: 'MIN', w, gap: 0 }, content); row.name = 'Property row';
      if (i < rows.length - 1) { const rule = bar(w, num('shape/border-width'), 'kit/property-grid-border', 0); rule.name = 'Row rule'; row.appendChild(rule); }
      grid.appendChild(row);
    });
    return grid;
  })());
  // TabItem is data, not a standalone widget: a label-only, top-position strip previews it.
  // Tab-state fills and inks are unexported. Fixed widths are fixture choices, not gpui defaults.
  const tabLayoutPreview = (labels) => {
    const segmented = !!num('look/segmented-tabs'), h = ctrl - (segmented ? 6 : 0);
    const row = box({ gap: num('space/xs') }, ...labels.map(s => {
      const label = upper(gpuiLine(themedFont(T(s, num('look/tonal') ? 14 : num('font/size/md'), 'color/text'), 'body'))); label.name = 'Tab label';
      if (num('look/tonal')) label.lineHeight = { unit: 'PIXELS', value: 20 };
      const tab = box({ w: 120, h, pad: [num('space/md'), 0], gap: num('space/sm') }, label); tab.name = 'Tab slot'; return tab;
    })); row.name = 'Tab row';
    if (!segmented) return row;
    const wrapper = box({ pad: [num('space/xs') / 2], gap: 0 }, row); wrapper.name = 'Tab capsule'; return wrapper;
  };
  put('TabItem', tabLayoutPreview(['Home']));
  // Horizontal non-floating Toolbar. Its children are supplied by the caller: four 32px
  // schematic actions here, not a checked IconButton recipe. Rounded borders consume layout space.
  put('Toolbar', (() => {
    const xs = num('space/xs'), sm = num('space/sm'), tonal = !!num('look/tonal');
    const provisional = roleShape('toolbar', 1000, 1000);
    const inset = tonal || provisional.cuts.some(x => x > 0) ? 0 : num('shape/border-width');
    const w = 4 * 32 + 3 * xs + 2 * (sm + inset);
    const h = tonal ? ctrl * 1.6 : 32 + 2 * (xs + inset);
    const bar = box({ w, h }); bar.layoutMode = 'NONE';
    const shape = roleShape('toolbar', w, h);
    paintShape(bar, 'kit/toolbar-bg', 'kit/toolbar-border', shape.cuts, shape.radius);
    ['format_bold', 'format_italic', 'format_underlined', 'list_bullets'].forEach((id, i) => {
      const action = box({ w: 32, h: 32, main: 'CENTER' }, ico(id, 18, 'kit/toolbar-fg'));
      action.name = 'Action'; bar.appendChild(action);
      action.x = sm + inset + i * (32 + xs); action.y = (h - 32) / 2;
    });
    return bar;
  })());

  // Navigation
  // App-bar recipe (surface, height, title type and inks) is unexported. Fixed example heights,
  // 360px width and caller-provided action slots are placeholders; only source-backed layout is checked.
  put('TopAppBar', (() => {
    const w = 360, h = 64, sm = num('space/sm'), xs = num('space/xs'), pad = sm + 4;
    const bar = box({ w, h, gap: 0 }); bar.layoutMode = 'NONE';
    const leading = box({ w: sz('touch-target'), h: 24, gap: 0, main: 'CENTER' }, ico('menu', num('font/size/lg') * 1.2));
    leading.name = 'App bar leading'; bar.appendChild(leading); leading.x = pad; leading.y = (h - leading.height) / 2;
    const title = upper(T('Title', 20)); title.name = 'App bar title'; bar.appendChild(title);
    title.x = pad + leading.width + sm; title.y = (h - title.height) / 2;
    const actions = box({ gap: xs }, ico('dots', 24), ico('search', 24)); actions.name = 'App bar actions'; bar.appendChild(actions);
    actions.x = w - pad - actions.width; actions.y = (h - actions.height) / 2;
    return bar;
  })());
  put('BottomAppBar', (() => {
    const w = 360, h = 72, md = num('space/md'), xs = num('space/xs');
    const bar = box({ w, h, gap: 0 }); bar.layoutMode = 'NONE';
    const items = box({ gap: xs }, ico('home', 24), ico('search', 24), ico('heart', 24)); items.name = 'App bar items'; bar.appendChild(items);
    items.x = md; items.y = (h - items.height) / 2;
    const trailing = box({ w: 40, h: 40, main: 'CENTER', gap: 0 }, ico('plus', 24)); trailing.name = 'App bar trailing'; bar.appendChild(trailing);
    trailing.x = w - md - trailing.width; trailing.y = (h - trailing.height) / 2;
    return bar;
  })());
  // Navigation geometry and pill choice are exported. Navigation paint and text roles are not:
  // colours and text sizes remain schematic, as do the unexported outlines and effects.
  const navPad = num('nav/container-padding'), navIcon = num('nav/icon-size');
  const navLabelGap = num('nav/rail-label-gap'), navIndicatorH = num('nav/indicator-h');
  const navShape = (node) => {
    const spec = flatShape(node.width, node.height);
    if (!num('nav/pill') && !spec.cuts.some(x => x > 0)) spec.radius = Math.min(num('shape/radius'), node.height / 2);
    paintShape(node, 'color/secondary-container', null, spec.cuts, spec.radius);
  };
  const navDestination = (title, iconName, selected, width, indicatorWidth) => {
    const ink = selected ? 'color/on-secondary-container' : 'color/text-muted';
    const icon = ico(iconName, navIcon, ink); icon.name = 'Navigation icon';
    const indicator = box({ w: indicatorWidth, h: navIndicatorH, main: 'CENTER', gap: 0, round: 999, fill: selected ? 'color/secondary-container' : null }, icon);
    indicator.name = 'Indicator';
    if (selected) navShape(indicator);
    const label = upper(T(title, 12, selected ? 'color/text' : 'color/text-muted')); label.name = 'Destination label';
    const dest = box({ dir: 'V', w: width, gap: navLabelGap }, indicator, label);
    dest.name = 'Destination';
    return dest;
  };
  put('NavigationBar', (() => {
    const width = 360, cell = (width - 2 * navPad) / 3;
    const row = box({ w: width, h: num('nav/bar-height'), pad: [navPad, 0], gap: 0, fill: 'color/surface-container' },
      ...['Home', 'Search', 'Saved'].map((name, i) => navDestination(name, ['home', 'search', 'heart'][i], i === 0, cell, num('nav/bar-indicator-width'))));
    row.counterAxisAlignItems = 'MIN'; row.paddingTop = navPad; row.paddingBottom = navPad + navLabelGap;
    return row;
  })());
  put('NavigationRail', (() => {
    const width = num('nav/rail-width');
    return box({ dir: 'V', w: width, pad: [0, navPad], gap: navPad, fill: 'color/surface' },
      ...['Home', 'Find', 'Saved'].map((name, i) => navDestination(name, ['home', 'search', 'heart'][i], i === 0, width, num('nav/indicator-w'))));
  })());
  // Width 240 is an example viewport; gpui fills its parent up to the exported maximum.
  const navDrawerWidth = Math.min(240, num('nav/drawer-max-width'));
  const navRow = (title, selected, width, withIcon = false) => {
    const icon = withIcon ? ico('home', navIcon, 'color/on-secondary-container') : null;
    if (icon) icon.name = 'Navigation icon';
    const label = upper(T(title, 14, selected ? 'color/on-secondary-container' : 'color/text')); label.name = 'Row label';
    const row = box({ w: width, h: num('nav/item-height'), pad: [num('nav/item-padding'), 0], gap: num('nav/item-content-gap') }, ...[icon, label].filter(Boolean));
    if (selected) navShape(row);
    return row;
  };
  put('NavigationDrawer', box({ dir: 'V', align: 'MIN', w: navDrawerWidth, pad: [navPad, navPad], gap: num('nav/item-gap'), fill: 'color/surface' },
    ...['Inbox', 'Sent', 'Drafts'].map((name, i) => navRow(name, i === 0, navDrawerWidth - 2 * navPad))));
  put('Breadcrumb', (() => {
    const f = num('font/size/sm');
    const crumb = (label, colour, formatted = true) => {
      const node = gpuiLine(themedFont(T(label, f, colour), 'body'));
      return formatted ? upper(node) : node;
    };
    return box({ gap: num('space/sm') }, crumb('Home', 'color/link'), crumb('/', 'color/text-disabled', false), crumb('Library', 'color/link'), crumb('/', 'color/text-disabled', false), crumb('Data', 'color/text'));
  })());
  // Page 2 of 10: idle outline arrows, primary current page and ghost other pages.
  // Pagination uses the flat Shape (not Button role), and sm page padding.
  put('Pagination', (() => {
    const sm = num('space/sm'), xs = num('space/xs'), bw = num('shape/border-width');
    const row = box({ gap: xs });
    for (const [i, label] of ['‹', '1', '2', '3', '4', '5', '…', '10', '›'].entries()) {
      if (label === '…') {
        const t = gpuiLine(themedFont(T(label, num('font/size/md'), 'color/text-muted'), 'body')); t.name = 'Page label';
        const ellipsis = box({ pad: [xs, 0], gap: 0 }, t); ellipsis.name = 'Page ellipsis'; row.appendChild(ellipsis); continue;
      }
      const variant = i === 0 || i === 8 ? 'outline' : i === 2 ? 'primary' : 'ghost';
      const edge = 'button/' + variant + '-idle-border';
      const t = gpuiLine(themedFont(T(label, num('font/size/md'), 'button/' + variant + '-idle-fg'), 'body')); t.name = 'Page label';
      const cut = flatShape(ctrl, ctrl).cuts.some(n => n > 0);
      // Rounded/square strokes contribute layout in gpui; chamfer strokes paint on a canvas.
      const inset = hasOutline(edge) && !cut ? bw : 0;
      const w = Math.max(ctrl, t.width + 2 * (sm + inset));
      const n = box({ w, h: ctrl, gap: 0 }); n.name = 'Page button';
      const shape = flatShape(w, ctrl); if (!cut) shape.radius = Math.min(num('shape/radius'), ctrl / 2);
      paintShape(n, 'button/' + variant + '-idle-bg', edge, shape.cuts, shape.radius);
      n.appendChild(t); t.layoutPositioning = 'ABSOLUTE'; t.x = (w - t.width) / 2; t.y = (ctrl - t.height) / 2;
      row.appendChild(n);
    }
    return row;
  })());
  // Settled current index 1. The 420px viewport is an example of gpui w_full; node-label
  // text inks are placeholders because Theme::step(...).text is not exported.
  put('Stepper', (() => {
    const sm = num('space/sm'), labels = ['Cart', 'Ship', 'Pay'], states = ['done', 'current', 'todo'];
    const steps = labels.map((label, i) => {
      const state = states[i];
      const t = upper(gpuiLine(themedFont(T(label, num('font/size/sm'), i === 2 ? 'color/text-muted' : 'color/text'), 'body'))); t.name = 'Step label';
      const item = box({ w: 26 + sm + t.width, h: 26, gap: 0 }); item.name = 'Step';
      const node = box({ w: 26, h: 26, gap: 0 }); node.name = 'Step node';
      const shape = flatShape(26, 26);
      paintShape(node, 'kit/step-' + state + '-bg', 'kit/step-' + state + '-border', shape.cuts, shape.radius);
      const mark = i === 0 ? box({ w: 15.6, h: 15.6, gap: 0 }, ico('check', 15.6, 'kit/step-done-fg')) : gpuiLine(themedFont(T(String(i + 1), num('font/size/sm'), 'kit/step-' + state + '-fg'), 'body')); mark.name = 'Step mark';
      node.appendChild(mark); mark.layoutPositioning = 'ABSOLUTE'; mark.x = (26 - mark.width) / 2; mark.y = (26 - mark.height) / 2;
      item.appendChild(node); node.layoutPositioning = 'ABSOLUTE'; node.x = 0; node.y = 0;
      item.appendChild(t); t.layoutPositioning = 'ABSOLUTE'; t.x = 26 + sm; t.y = (26 - t.height) / 2;
      return item;
    });
    const railWidth = (420 - steps.reduce((sum, item) => sum + item.width, 0) - 4 * sm) / 2;
    const row = box({ w: 420, h: 26, gap: sm });
    steps.forEach((item, i) => {
      row.appendChild(item);
      if (i < 2) {
        // Rectangles cannot contain a fill child; use a fixed-size frame around the rail.
        const frame = box({ w: railWidth, h: 2, gap: 0, fill: 'color/border' }); frame.name = 'Step connector';
        if (i === 0) { const fill = bar(railWidth, 2, 'color/primary', 0); fill.name = 'Connector fill'; frame.appendChild(fill); fill.layoutPositioning = 'ABSOLUTE'; fill.x = fill.y = 0; }
        row.appendChild(frame);
      }
    });
    return row;
  })());
  // TreeView preview: enabled, unselected rows. Selection/shape and glyph are schematic.
  put('TreeView', (() => {
    const tree = box({ dir: 'V', align: 'MIN', w: 200, gap: 0 });
    const xs = num('space/xs'), sm = num('space/sm'), icon = num('size/icon-sm');
    for (const [label, depth, expandable] of [['src', 0, true], ['lib.rs', 1, false], ['main.rs', 1, false], ['docs', 0, true]]) {
      const row = box({ w: 200, h: ctrl * 0.8, gap: 0, fill: 'kit/row-off-bg' });
      row.name = 'Tree row';
      const glyph = box({ w: icon, h: icon, gap: 0 }); glyph.name = 'Tree chevron slot';
      if (expandable) glyph.appendChild(ico(label === 'src' ? 'chevron_down' : 'chevron_right', icon, 'color/text-muted'));
      row.appendChild(glyph); glyph.layoutPositioning = 'ABSOLUTE'; glyph.x = sm + depth * 16; glyph.y = (row.height - icon) / 2;
      const title = gpuiLine(themedFont(T(label, num('font/size/md'), 'color/text'), 'body')); title.name = 'Tree label';
      row.appendChild(title); title.layoutPositioning = 'ABSOLUTE'; title.x = sm + depth * 16 + icon + xs; title.y = (row.height - title.height) / 2;
      tree.appendChild(row);
    }
    return tree;
  })());
  // Menu::new default width and idle MenuItem geometry. MenuItem is data, so its standalone
  // fixture below is the same row preview at a chosen width, not an independently rendered widget.
  const menuHalf = num('space/xs') / 2;
  const menuMinHeight = num('size/menu-row-min-height');
  const menuProbe = upper(themedFont(T('Open', tonalLook ? 14 : num('font/size/md')), 'body'));
  if (tonalLook) menuProbe.lineHeight = { unit: 'PIXELS', value: 20 };
  else gpuiLine(menuProbe);
  const menuRowHeight = Math.max(menuMinHeight, menuProbe.height + 2 * menuHalf);
  menuProbe.remove();
  const menuRow = (title, width, shortcut = null) => {
    const slot = box({ w: (sz('icon-sm') + menuHalf) * 0.7, h: 1, gap: 0 });
    slot.name = 'Check slot';
    const label = upper(themedFont(T(title, tonalLook ? 14 : num('font/size/md')), 'body'));
    if (tonalLook) label.lineHeight = { unit: 'PIXELS', value: 20 }; // M3 LabelLarge
    else gpuiLine(label);
    const key = shortcut ? gpuiLine(themedFont(T(shortcut, num('font/size/sm'), 'color/text-muted'), 'body')) : null;
    const h = Math.max(menuMinHeight, Math.max(slot.height, label.height, key?.height ?? 0) + 2 * menuHalf);
    const row = box({ w: width, h, pad: [num('space/md'), menuHalf], gap: num('space/sm') }, slot, label);
    label.layoutSizingHorizontal = 'FILL';
    if (key) row.appendChild(key);
    return row;
  };
  put('Menu', (() => {
    const width = 220, pad = num('space/xs') + 2;
    const shape = roleShape('menu', width, 2 * pad + 2 * menuRowHeight + menuHalf);
    const inset = hasOutline('kit/popup-border') && !shape.cuts.some(x => x > 0) ? num('shape/border-width') : 0;
    const inner = width - 2 * (pad + inset);
    const menu = box({ dir: 'V', align: 'MIN', w: width, pad: [pad + inset, pad + inset], gap: menuHalf },
      menuRow('Open', inner), menuRow('Save', inner));
    const actual = roleShape('menu', menu.width, menu.height);
    paintShape(menu, 'kit/popup-bg', 'kit/popup-border', actual.cuts, actual.radius);
    return menu;
  })());
  // Open wrappers delegate to Menu with width 200; their trigger/placement is schematic.
  const overlayMenuPanel = (labels, width = 200) => {
    const pad = num('space/xs') + 2;
    const shape = roleShape('menu', width, 2 * pad + labels.length * menuRowHeight + (labels.length - 1) * menuHalf);
    const inset = hasOutline('kit/popup-border') && !shape.cuts.some(x => x > 0) ? num('shape/border-width') : 0;
    const panel = box({ dir: 'V', align: 'MIN', w: width, pad: [pad + inset, pad + inset], gap: menuHalf },
      ...labels.map(label => menuRow(label, width - 2 * (pad + inset))));
    panel.name = 'Open menu panel';
    const actual = roleShape('menu', panel.width, panel.height);
    paintShape(panel, 'kit/popup-bg', 'kit/popup-border', actual.cuts, actual.radius);
    return panel;
  };
  put('DropdownMenu', box({ dir: 'V', align: 'MIN', gap: 4 }, box({ w: 140, h: ctrl, pad: [12, 0], fill: 'color/surface', stroke: 'color/outline', round: true, main: 'SPACE_BETWEEN' }, T('Actions', 14), ch()), overlayMenuPanel(['Edit', 'Share'])));
  put('Tabs', tabLayoutPreview(['One', 'Two', 'Three']));
  // One open, settled Accordion item; glyph is a schematic chevron, not gpui's text glyph.
  put('Accordion', (() => {
    const w = 280, md = num('space/md'), lg = num('space/lg'), sm = num('space/sm');
    const cut = num('shape/chamfer') > 0 && String(num('shape/chamfered-corners')).includes('1');
    const inset = cut ? 0 : num('shape/border-width');
    const title = upper(gpuiLine(themedFont(T('Section', num('font/size/md'), 'color/primary'), 'body')));
    title.name = 'Accordion title';
    const glyph = ico('chevron_down', sz('icon-sm'), 'color/primary'); glyph.name = 'Accordion glyph';
    const head = box({ w: w - 2 * inset, h: Math.max(ctrl, title.height, sz('icon-sm')), pad: [md, 0], gap: sm }, glyph, title);
    head.name = 'Accordion header';
    const bodyText = gpuiLine(themedFont(T('Expanded content', num('font/size/sm'), 'color/text-muted'), 'body'));
    bodyText.name = 'Accordion body text';
    const body = box({ dir: 'V', align: 'MIN', w: w - 2 * inset, gap: 0 }, bodyText);
    body.paddingLeft = body.paddingRight = lg + 4; body.paddingBottom = md; body.name = 'Accordion body';
    const frame = box({ dir: 'V', align: 'MIN', w, gap: 0 }, head, body);
    frame.paddingLeft = frame.paddingRight = frame.paddingTop = frame.paddingBottom = inset;
    const spec = flatShape(frame.width, frame.height);
    if (spec.cuts.some(x => x > 0)) {
      const [tl,tr,br,bl] = spec.cuts, v = figma.createVector(), h = frame.height;
      v.vectorPaths = [{ windingRule: 'NONZERO', data: `M ${tl} 0 L ${w-tr} 0 L ${w} ${tr} L ${w} ${h-br} L ${w-br} ${h} L ${bl} ${h} L 0 ${h-bl} L 0 ${tl} Z` }];
      v.fills = []; bindStroke(v, 'color/border'); v.strokeWeight = num('shape/border-width'); v.strokeAlign = 'INSIDE';
      frame.insertChild(0, v); v.layoutPositioning = 'ABSOLUTE'; v.x = v.y = 0;
    } else {
      bindStroke(frame, 'color/border'); frame.strokeWeight = num('shape/border-width'); frame.strokeAlign = 'INSIDE';
      frame.cornerRadius = Math.min(num('shape/radius'), frame.height / 2);
    }
    return frame;
  })());

  // Data display and feedback
  put('Tooltip / DodaiTooltip', (() => {
    const cut = num('shape/chamfer') > 0 && String(num('shape/chamfered-corners')).includes('1');
    const inset = !tonalLook && !cut ? num('shape/border-width') : 0;
    const label = gpuiLine(themedFont(T('Tooltip', num('font/size/sm'), 'kit/tooltip-fg'), 'body'));
    const tip = box({ pad: [num('space/sm') + inset, (tonalLook ? 0 : num('space/xs')) + inset], gap: 0 }, label);
    if (tonalLook) tip.minHeight = sz('icon');
    const shape = tonalLook ? roleShape('tooltip', tip.width, tip.height) : flatShape(tip.width, tip.height);
    if (!tonalLook && !shape.cuts.some(x => x > 0)) shape.radius = num('shape/radius');
    paintShape(tip, 'kit/tooltip-bg', tonalLook ? null : 'color/border-strong', shape.cuts, shape.radius);
    return tip;
  })());
  // RichTooltip::render: plain text, body family and a compact example below the max width.
  // Its non-tonal border is border-strong (not kit/tooltip-rich-border).
  put('RichTooltip', (() => {
    const cut = num('shape/chamfer') > 0 && String(num('shape/chamfered-corners')).includes('1');
    const inset = !tonalLook && !cut ? num('shape/border-width') : 0;
    const title = gpuiLine(themedFont(T('Title', num('font/size/md'), tonalLook ? 'color/on-surface-variant' : 'color/text'), 'body')); title.name = 'Rich title';
    const body = gpuiLine(themedFont(T('More details', num('font/size/sm'), tonalLook ? 'color/on-surface-variant' : 'color/text-muted'), 'body')); body.name = 'Rich body';
    const action = gpuiLine(themedFont(T('Learn more', num('font/size/sm'), 'color/primary'), 'body')); action.name = 'Rich action';
    const actionRow = box({ dir: 'V', align: 'MIN', pad: [0, 0], gap: 0 }, action); actionRow.name = 'Action row';
    actionRow.paddingTop = tonalLook ? 8 : 0;
    const tip = box({ dir: 'V', align: 'MIN', pad: [(tonalLook ? 16 : num('space/md')) + inset, (tonalLook ? 12 : num('space/md')) + inset], gap: tonalLook ? 4 : num('space/xs') }, title, body, actionRow);
    const shape = tonalLook ? roleShape('richtooltip', tip.width, tip.height) : flatShape(tip.width, tip.height);
    if (!tonalLook && !shape.cuts.some(x => x > 0)) shape.radius = num('shape/radius');
    paintShape(tip, 'kit/tooltip-rich-bg', tonalLook ? null : 'color/border-strong', shape.cuts, shape.radius);
    return tip;
  })());
  // Popover (open, non-bare) and HoverCard (open): caller-supplied single-line content.
  // Popup outline consumes layout space on rounded/square shapes, inferred from shaped_base.
  const popupPreview = (content, width) => {
    const cuts = roleShape('menu', 1000, 1000).cuts;
    const inset = hasOutline('kit/popup-border') && !cuts.some(n => n > 0) ? num('shape/border-width') : 0;
    const label = gpuiLine(themedFont(T(content, num('font/size/md'), 'color/text'), 'body')); label.name = 'Popup content';
    const frame = box({ dir: 'V', align: 'MIN', ...(width ? { w: width } : {}), pad: [num('space/md') + inset, num('space/md') + inset], gap: 0 }, label);
    const shape = roleShape('menu', frame.width, frame.height);
    paintShape(frame, 'kit/popup-bg', 'kit/popup-border', shape.cuts, shape.radius);
    return frame;
  };
  put('Popover', popupPreview('Anchored content'));
  // Toast::build: fixed control height, natural width, flat theme Shape and a success tone strip.
  // Its rounded/square border consumes layout space; a chamfer is painted on a canvas instead.
  put('Toast', (() => {
    const h = num('shape/control-height');
    const bits = String(num('shape/chamfered-corners'));
    const chamfer = num('shape/chamfer');
    const isCut = chamfer > 0 && bits.includes('1');
    const inset = isCut ? 0 : num('shape/border-width');
    const f = figma.createFrame();
    f.fills = [];
    f.layoutMode = 'HORIZONTAL';
    f.resize(100, h);
    f.layoutSizingHorizontal = 'HUG';
    f.layoutSizingVertical = 'FIXED';
    f.primaryAxisAlignItems = 'MIN';
    f.counterAxisAlignItems = 'CENTER';
    f.paddingLeft = num('space/md') + 4 + inset;
    f.paddingRight = num('space/md') + inset;
    f.itemSpacing = num('space/sm');
    const icon = ico('check', sz('icon-sm'), 'color/success');
    icon.name = 'Tone icon';
    f.appendChild(icon);
    const message = T('Saved', num('font/size/md'), 'color/text');
    message.lineHeight = { unit: 'PERCENT', value: (1 + Math.sqrt(5)) * 50 };
    f.appendChild(message);
    const stripe = figma.createRectangle();
    stripe.name = 'Tone bar';
    stripe.resize(4, h - 2 * inset);
    bindFill(stripe, 'color/success');
    f.appendChild(stripe);
    stripe.layoutPositioning = 'ABSOLUTE';
    stripe.x = stripe.y = inset;
    const cut = Math.min(chamfer, Math.min(f.width, h) / 3);
    const cuts = [0, 1, 2, 3].map(i => bits[i] === '1' ? cut : 0);
    paintShape(f, 'color/surface-raised', 'color/border-strong', cuts, num('shape/radius'));
    return f;
  })());
  // the banner's fill and text come from the design's own kit tokens
  // Default Info Banner: message flexes and the dismiss icon sits at the end; width is a fixture choice.
  put('Banner', (() => {
    const edge = 'kit/alert-info-banner-border';
    const cut = num('shape/chamfer') > 0 && String(num('shape/chamfered-corners')).includes('1');
    const inset = hasOutline(edge) && !cut ? num('shape/border-width') : 0;
    const label = gpuiLine(themedFont(T('Update available', num('font/size/md'), 'kit/alert-info-banner-fg'), 'body')); label.name = 'Banner message';
    const icon = ico('close', sz('icon-sm'), 'kit/alert-info-banner-fg'); icon.name = 'Dismiss icon';
    const row = box({ w: 360, pad: [num('space/md') + inset, num('space/sm') + inset], gap: num('space/md'), main: 'MIN' }, label, icon);
    label.layoutSizingHorizontal = 'FILL';
    const shape = flatShape(row.width, row.height);
    if (!shape.cuts.some(x => x > 0)) shape.radius = num('shape/radius');
    paintShape(row, 'kit/alert-info-banner-bg', edge, shape.cuts, shape.radius);
    return row;
  })());
  // Explicit Ring style: gpui renders eight bars for this override; the design default is not exported.
  // Phase 0 of spinner_alpha, not an animation or a claim about the default style.
  put('Spinner', (() => {
    const row = box({ w: 53, h: 20, gap: 0 }); row.layoutMode = 'NONE';
    for (let i = 0; i < 8; i++) {
      const a = 1 - ((8 - i) % 8) / 8 * 0.85, h = 8 + 12 * a;
      const b = box({ w: 4, h, gap: 0 }); b.name = 'Spinner bar ' + (i + 1);
      const shape = flatShape(4, h);
      if (!shape.cuts.some(x => x > 0)) shape.radius = Math.min(num('shape/radius'), 1);
      paintShape(b, 'color/primary', null, shape.cuts, shape.radius, a);
      row.appendChild(b); b.x = i * 7; b.y = 20 - h;
    }
    return row;
  })());
  // 60% determinate, no wavy variant. Tonal track leaves gpui's stroke-width gap at each end.
  put('CircularProgress', (() => {
    const size = tonal ? 48 : 56, weight = tonal ? 4 : 5, start = -Math.PI / 2;
    const g = box({ w: size, h: size }); g.layoutMode = 'NONE';
    const ring = (name, ink) => { const e = figma.createEllipse(); e.name = name; e.resize(size, size); e.fills = []; bindStroke(e, ink); e.strokeWeight = weight; e.strokeAlign = 'INSIDE'; g.appendChild(e); return e; };
    const track = ring('Circular track', 'kit/progress-track');
    if (tonal) { const gap = Math.min(weight * 1.5 / (size / 2 - weight / 2), 0.5); track.arcData = { startingAngle: start + Math.PI * 2 * 0.6 + gap, endingAngle: start + Math.PI * 2 - gap, innerRadius: 0 }; }
    const fill = ring('Circular fill', 'kit/progress-fill');
    fill.arcData = { startingAngle: start, endingAngle: start + Math.PI * 2 * 0.6, innerRadius: 0 };
    const label = gpuiLine(themedFont(T('60%', size * 0.26, 'color/text'), 'display')); label.name = 'Circular label';
    g.appendChild(label); label.x = size / 2 - label.width / 2; label.y = size / 2 - label.height / 2;
    return g;
  })());
  // A stopped cycle at phase .35, matching gpui's indeterminate_segment and screenshot fixture.
  // Unlike determinate progress, an indeterminate bar has no segment separators.
  const indeterminateHeight = num('space/sm') + 2;
  const indeterminate = box({ w: 220, h: indeterminateHeight, gap: 0 });
  const trackShape = flatShape(220, indeterminateHeight);
  paintShape(indeterminate, 'kit/progress-track', 'kit/progress-border', trackShape.cuts, trackShape.radius);
  const indeterminateFill = box({ w: 220 * 0.3, h: indeterminateHeight, gap: 0 });
  const fillShape = flatShape(220 * 0.3, indeterminateHeight);
  paintShape(indeterminateFill, 'kit/progress-fill', null, fillShape.cuts, fillShape.radius);
  indeterminate.appendChild(indeterminateFill); indeterminateFill.layoutPositioning = 'ABSOLUTE'; indeterminateFill.x = 220 * (-0.3 + 1.3 * 0.35); indeterminateFill.y = 0;
  put('IndeterminateBar', indeterminate);
  // Fixed example width; gpui defaults to fill width and 14px height. No shimmer is drawn.
  const skeleton = box({ w: 200, h: 14, gap: 0 });
  const skeletonShape = flatShape(200, 14);
  if (!skeletonShape.cuts.some(x => x > 0)) skeletonShape.radius = Math.min(num('shape/radius'), 14 / 4);
  paintShape(skeleton, 'color/surface-raised', null, skeletonShape.cuts, skeletonShape.radius);
  put('Skeleton', skeleton);
  // Caller-sized stopped Skeleton examples; the 8px group gap is a preview choice, not a gpui default.
  put('Skeleton examples', box({ dir: 'V', align: 'MIN', gap: 8 }, ...[[200, 14], [140, 14], [200, 64]].map(([w, h], i) => {
    const example = box({ w, h, gap: 0 }); example.name = `Skeleton example ${i + 1}`;
    const shape = flatShape(w, h);
    if (!shape.cuts.some(x => x > 0)) shape.radius = Math.min(num('shape/radius'), h / 4);
    paintShape(example, 'color/surface-raised', null, shape.cuts, shape.radius);
    return example;
  })));
  // Divider uses gpui's literal HAIRLINE (1px), not the size/hairline token. Theme::divider
  // is not exported: color/border is a documented placeholder even where the values coincide.
  put('Divider', bar(200, 1, 'color/border', 0));
  // gpui uses the base shape (not a role shape), with rounded radius capped for a small control.
  const kbdHeight = sz('chip-height');
  const kbdRadius = Math.min(num('shape/radius'), (kbdHeight - 2) / 4);
  const kbdChamfer = num('shape/chamfer');
  const kbdSides = String(num('shape/chamfered-corners'));
  const kbdCorners = [...kbdSides].map((enabled) => kbdChamfer > 0 && enabled === '1'
    ? { kind: 'cut', r: kbdChamfer }
    : { kind: kbdRadius > 0 ? 'round' : 'square', r: kbdRadius });
  const kbd = box({ h: kbdHeight, pad: [sz('chip-pad'), 0], fill: 'color/surface-raised', stroke: 'color/border-strong', sw: num('shape/border-width') }, themedFont(T('⌘ K', num('font/size/xs'), 'color/text-muted'), 'mono'));
  shapeFrame(kbd, null, 'color/surface-raised', 'color/border-strong', num('shape/border-width'), kbdCorners);
  put('Kbd', kbd);
  // The row height hook and selected marker/outline are not exported. The 56px row height
  // remains schematic; known flat shape, horizontal spacing and row paints follow gpui.
  const listRow = (title, selected) => {
    const w = 280, h = 56, state = selected ? 'on' : 'off';
    const row = box({ w, h, pad: [num('space/md'), num('space/xs') / 2], gap: num('space/sm') });
    const chamfer = num('shape/chamfer'), bits = String(num('shape/chamfered-corners'));
    const cuts = [0, 1, 2, 3].map(i => bits[i] === '1' ? Math.min(chamfer, Math.min(w, h) / 3) : 0);
    paintShape(row, `kit/row-${state}-bg`, null, cuts, Math.min(num('shape/radius'), h / 2));
    const label = upper(themedFont(T(title, tonalLook ? 16 : num('font/size/md'), `kit/row-${state}-fg`), 'body'));
    if (tonalLook) label.lineHeight = { unit: 'PIXELS', value: 24 }; // M3 BodyLarge
    else gpuiLine(label);
    row.appendChild(label);
    return row;
  };
  put('List', box({ dir: 'V', align: 'MIN', w: 280, gap: num('space/xs') / 2 }, listRow('One', true), listRow('Two', false)));
  // Table widths are fixture choices; the container and row shape are schematic. Source-backed
  // header/row content uses fixed control-height scales and md + xs cell insets.
  const tablePreview = (dataTable) => {
    const w = dataTable ? 420 : 320, md = num('space/md'), xs = num('space/xs');
    const headers = dataTable ? ['Name', 'Status', 'Qty'] : ['Name', 'Qty'];
    const rows = dataTable ? [['Alpha','Active','3'], ['Beta','Paused','9'], ['Gamma','Active','4']] : [['Alpha','3'], ['Beta','9']];
    const gutter = dataTable ? 40 : 0;
    const widths = dataTable ? [140, 140, w - 2 * md - gutter - 280] : [(w - 2 * md) / 2, (w - 2 * md) / 2];
    const table = box({ dir: 'V', align: 'MIN', w, gap: 0, fill: 'color/surface', stroke: 'color/border', round: true });
    const header = box({ w, h: ctrl * 0.85, gap: 0, fill: 'color/surface-raised' }); header.name = 'Table header';
    // Checkbox itself is a schematic stand-in; 40px column is gpui DataTable default.
    if (dataTable) {
      const check = box({ w: num('size/selection-box'), h: num('size/selection-box'), stroke: 'color/border-strong', round: true });
      check.name = 'Header checkbox placeholder'; header.appendChild(check); check.layoutPositioning = 'ABSOLUTE'; check.x = md; check.y = (header.height - check.height) / 2;
    }
    const placeCells = (row, labels, isHeader) => {
      let x = md + gutter;
      labels.forEach((s, i) => {
        const label = gpuiLine(themedFont(T(s, num(isHeader ? 'font/size/sm' : 'font/size/md'), isHeader ? 'color/text-muted' : 'color/text'), 'body'));
        if (isHeader) upper(label);
        label.name = 'Table cell'; row.appendChild(label); label.layoutPositioning = 'ABSOLUTE';
        label.x = x + xs; label.y = (row.height - label.height) / 2; x += widths[i];
      });
    };
    placeCells(header, headers, true); table.appendChild(header);
    const body = dataTable ? box({ dir: 'V', align: 'MIN', w, h: 280, gap: 0 }) : table;
    if (dataTable) body.name = 'Table viewport';
    rows.forEach(cells => {
      const row = box({ w, h: ctrl, gap: 0, fill: 'kit/row-off-bg' }); row.name = 'Table row';
      const line = bar(w, 1, 'color/border', 0); line.name = 'Table row rule'; row.appendChild(line); line.layoutPositioning = 'ABSOLUTE'; line.x = 0; line.y = 0;
      placeCells(row, cells, false); body.appendChild(row);
    });
    if (dataTable) {
      table.appendChild(body);
      const footer = box({ w, h: ctrl * 0.85, gap: 0, fill: 'color/surface-raised' }); footer.name = 'Table footer';
      const info = gpuiLine(themedFont(T('3 of 3 rows', num('font/size/xs'), 'color/text-muted'), 'body')); info.name = 'Table footer count';
      footer.appendChild(info); info.layoutPositioning = 'ABSOLUTE'; info.x = md; info.y = (footer.height-info.height)/2;
      const selected = gpuiLine(themedFont(T('0 selected', num('font/size/xs'), 'color/text-muted'), 'body')); selected.name = 'Table footer selected';
      footer.appendChild(selected); selected.layoutPositioning = 'ABSOLUTE'; selected.x = w - md - selected.width; selected.y = (footer.height-selected.height)/2;
      table.appendChild(footer);
    }
    return table;
  };
  put('Table', tablePreview(false));
  // Default Info timeline events. The last rail is background-coloured in gpui, not absent.
  put('Timeline', (() => {
    const md = num('space/md');
    const rows = ['Created', 'Shipped', 'Delivered'].map((s, i) => {
      const label = upper(gpuiLine(themedFont(T(s, num('font/size/md'), 'color/text'), 'body'))); label.name = 'Event title';
      const body = box({ dir: 'V', align: 'MIN', gap: 0 }, label); body.paddingLeft = 12 + md; body.paddingBottom = md; body.name = 'Event body';
      const row = box({ align: 'MIN', gap: 0 }, body); row.name = 'Timeline row';
      const mark = box({ w: 12, h: 12, gap: 0 }); mark.name = 'Event marker';
      const shape = flatShape(12, 12); paintShape(mark, 'color/info', null, shape.cuts, shape.radius);
      row.appendChild(mark); mark.layoutPositioning = 'ABSOLUTE'; mark.x = mark.y = 0;
      const rail = bar(2, Math.max(0.01, row.height - 12), i < 2 ? 'color/border-strong' : 'color/background', 0); rail.name = 'Event rail';
      row.appendChild(rail); rail.layoutPositioning = 'ABSOLUTE'; rail.x = 5; rail.y = 12;
      return row;
    });
    return box({ dir: 'V', align: 'MIN', gap: 0 }, ...rows);
  })());
  // Explicit non-Info tones, with the same default Timeline geometry and no optional fields.
  put('Timeline / statuses', (() => {
    const md = num('space/md');
    const rows = [['Success', 'color/success'], ['Warning', 'color/warning'], ['Danger', 'color/danger']].map(([s, ink], i) => {
      const label = upper(gpuiLine(themedFont(T(s, num('font/size/md'), 'color/text'), 'body'))); label.name = 'Event title';
      const body = box({ dir: 'V', align: 'MIN', gap: 0 }, label); body.paddingLeft = 12 + md; body.paddingBottom = md; body.name = 'Event body';
      const row = box({ align: 'MIN', gap: 0 }, body); row.name = 'Timeline row';
      const mark = box({ w: 12, h: 12, gap: 0 }); mark.name = 'Event marker';
      const shape = flatShape(12, 12); paintShape(mark, ink, null, shape.cuts, shape.radius);
      row.appendChild(mark); mark.layoutPositioning = 'ABSOLUTE'; mark.x = mark.y = 0;
      const rail = bar(2, Math.max(0.01, row.height - 12), i < 2 ? 'color/border-strong' : 'color/background', 0); rail.name = 'Event rail';
      row.appendChild(rail); rail.layoutPositioning = 'ABSOLUTE'; rail.x = 5; rail.y = 12;
      return row;
    });
    return box({ dir: 'V', align: 'MIN', gap: 0 }, ...rows);
  })());
  // Explicit analog face override at illustrative midnight; gpui's clock runs live.
  put('Clock', (() => {
    const face = box({ w: 180, h: 180 }); face.name = 'Clock face'; face.layoutMode = 'NONE';
    const hand = (name, w, h, x, y, ink) => { const n = bar(w, h, ink, 0); n.name = name; face.appendChild(n); n.x = x; n.y = y; };
    hand('Hour hand', 4, 45, 88, 45, 'color/text');
    hand('Minute hand', 3, 66.6, 88.5, 23.4, 'color/text');
    hand('Second hand', 1.5, 90, 89.25, 12.6, 'color/primary');
    const readout = gpuiLine(themedFont(T('00:00:00', num('font/size/xl'), 'color/text'), 'display')); readout.name = 'Clock readout';
    return box({ dir: 'V', gap: num('space/sm') }, face, readout);
  })());
  // Fresh stopped stopwatch; buttons are schematic placeholders, not Button recipes.
  put('Stopwatch', (() => {
    const readout = gpuiLine(themedFont(T('00:00.00', num('font/size/xxl') * 1.4, 'color/text'), 'mono')); readout.name = 'Stopwatch readout';
    const controls = box({ gap: num('space/sm') }, ...['Start', 'Lap', 'Reset'].map(s => { const t = upper(gpuiLine(themedFont(T(s, num('font/size/md'), 'color/text'), 'body'))); const b = box({ h: num('shape/control-height'), pad: [20, 0], gap: 0 }, t); b.name = 'Stopwatch control'; return b; })); controls.name = 'Stopwatch controls';
    return box({ dir: 'V', gap: num('space/md') }, readout, controls);
  })());
  // gpui CodeBlock: plain language, default line numbers and Copy header. Width is a preview choice.
  put('CodeBlock', (() => {
    const md = num('space/md'), sm = num('space/sm'), xs = num('space/xs');
    const size = num('font/size/sm'), small = num('font/size/xs');
    const root = box({ dir: 'V', w: 320, align: 'MIN', gap: 0 });
    const head = box({ w: 320, pad: [md, xs], gap: 0 }); head.name = 'Code header';
    const copy = gpuiLine(themedFont(T('Copy', small, 'color/text-muted'), 'mono')); copy.name = 'Copy label';
    head.appendChild(copy); copy.layoutPositioning = 'ABSOLUTE'; copy.x = 320 - md - copy.width; copy.y = xs;
    // Header's empty language still occupies the line height of the Copy label.
    head.minHeight = copy.height + 2 * xs;
    root.appendChild(head);
    const body = box({ dir: 'V', w: 320, pad: [0, sm], gap: 0, align: 'MIN' }); body.name = 'Code body';
    ['fn main() {', '    run();', '}'].forEach((line, i) => {
      const row = box({ w: 320, gap: 0, align: 'MIN' }); row.name = 'Code row'; row.minHeight = size * 1.6;
      const gutter = box({ w: 22, gap: 0, main: 'MAX', pad: [0, 0] }); gutter.name = 'Line gutter';
      const n = gpuiLine(themedFont(T(String(i + 1), size, 'color/text-disabled'), 'mono')); gutter.appendChild(n); n.x = 22 - sm - n.width;
      n.layoutPositioning = 'ABSOLUTE'; n.x = 22 - sm - n.width; n.y = 0;
      row.appendChild(gutter); const content = box({ gap: 0, pad: [xs, 0] }); content.name = 'Code text';
      content.appendChild(gpuiLine(themedFont(T(line, size, 'color/text'), 'mono'))); row.appendChild(content); body.appendChild(row);
    });
    root.appendChild(body);
    const shape = flatShape(root.width, root.height); paintShape(root, 'color/surface-raised', 'color/border', shape.cuts, shape.radius);
    return root;
  })());
  // Settled CountUp(12480), default decimals/size: fmt_num formats the value as 12.5k.
  put('Stat (CountUp)', (() => {
    const value = gpuiLine(themedFont(T('12.5k', num('font/size/lg'), 'color/text'), 'mono'));
    value.name = 'CountUp value';
    return box({ gap: 0 }, value);
  })());
  // Fixed example viewport: sheet surfaces/scrim and IconButton appearance are deliberately omitted.
  const sheetLayoutPreview = (kind) => {
    const lg = num('space/lg'), md = num('space/md'), ctrl = num('shape/control-height');
    const root = box({ w: 640, h: 480 }); root.layoutMode = 'NONE';
    const bottom = kind === 'bottom', full = kind === 'full';
    const w = bottom || full ? 640 : 320, h = bottom ? 280 : 480;
    const panel = box({ w, h }); panel.name = 'Sheet panel'; panel.layoutMode = 'NONE';
    root.appendChild(panel); panel.x = full || bottom ? 0 : 320; panel.y = bottom ? 200 : 0;
    const label = upper(gpuiLine(themedFont(T(bottom ? 'Bottom sheet' : full ? 'Full-screen dialog' : 'Side sheet', num('font/size/lg'), 'color/text'), 'display'))); label.name = 'Sheet title';
    if (bottom) {
      const hw = sz('sheet-handle-w'), hh = sz('sheet-handle-h');
      const handle = box({ w: hw, h: hh, fill: num('look/tonal') ? 'color/on-surface-variant' : 'color/border-strong' }); handle.name = 'Sheet handle';
      panel.appendChild(handle); handle.x = (w - hw) / 2; handle.y = lg;
      panel.appendChild(label); label.x = (w - label.width) / 2; label.y = lg + hh + md;
    } else {
      const close = box({ w: ctrl, h: ctrl }); close.name = 'Close placeholder'; panel.appendChild(close);
      close.x = full ? lg : w - lg - ctrl; close.y = lg;
      panel.appendChild(label); label.x = full ? lg + ctrl + md : lg; label.y = lg + (ctrl - label.height) / 2;
    }
    const body = box({ w: w - 2 * lg, h: 1 }); body.name = 'Sheet body placeholder';
    panel.appendChild(body); body.x = lg; body.y = bottom ? label.y + label.height + md : lg + ctrl + (full ? lg : md);
    return root;
  };
  put('SideSheet', sheetLayoutPreview('side'));
  put('BottomSheet', sheetLayoutPreview('bottom'));
  // Four caller-supplied 120px-high slides, initial uncontained window of three; arrow art is schematic.
  put('Carousel', (() => {
    const gap = num('look/tonal') ? 8 : num('space/md'), sm = num('space/sm'), xs = num('space/xs');
    const side = num('shape/control-height'), d = sz('bar-thickness');
    const viewportW = 3 * 160 + 2 * gap, rowH = Math.max(120, side), w = viewportW + 2 * (side + sm);
    const root = box({ w, h: rowH + sm + d, gap: 0 }); root.layoutMode = 'NONE';
    const row = box({ w, h: rowH, gap: 0 }); row.layoutMode = 'NONE'; row.name = 'Carousel row'; root.appendChild(row);
    const arrow = (name, glyph, x) => {
      const a = box({ w: side, h: side, main: 'CENTER', gap: 0 }, T(glyph, num('font/size/lg'), 'color/text-muted'));
      a.name = name; row.appendChild(a); a.x = x; a.y = (rowH - side) / 2;
    };
    arrow('Previous arrow placeholder', '‹', 0);
    const track = box({ w: viewportW, h: 120, gap }); track.name = 'Carousel viewport'; track.clipsContent = true;
    for (let i = 0; i < 3; i++) {
      const slot = box({ w: 160, h: 120, gap: 0, fill: 'color/surface-raised' }); slot.name = `Carousel slot ${i + 1}`; track.appendChild(slot);
    }
    row.appendChild(track); track.x = side + sm; track.y = (rowH - 120) / 2;
    arrow('Next arrow placeholder', '›', side + sm + viewportW + sm);
    const dots = box({ w: d * 4 + xs, h: d, gap: xs }); dots.name = 'Carousel indicators';
    const active = bar(d * 3, d, 'color/primary', 0); active.name = 'Active page'; dots.appendChild(active);
    const inactive = bar(d, d, 'color/border-strong', 0); inactive.name = 'Other page'; dots.appendChild(inactive);
    root.appendChild(dots); dots.x = (w - dots.width) / 2; dots.y = rowH + sm;
    return root;
  })());
  // Explicit failed-load Image example: the fallback's inherited font is a placeholder.
  put('Image', (() => {
    const frame = box({ w: 240, h: 150, gap: 0 }); frame.clipsContent = true;
    const shape = flatShape(240, 150);
    paintShape(frame, 'color/surface-raised', 'color/border', shape.cuts, shape.radius);
    const label = gpuiLine(themedFont(T('image unavailable', num('font/size/md'), 'color/text-muted'), 'body'));
    label.name = 'Image fallback'; frame.appendChild(label); label.layoutPositioning = 'ABSOLUTE';
    label.x = (240 - label.width) / 2; label.y = (150 - label.height) / 2;
    return frame;
  })());
  // Markdown example: a plain paragraph and two list items at depths 0 and 1.
  put('Markdown', (() => {
    const size = num('font/size/md');
    const line = (content, ink) => gpuiLine(themedFont(T(content, size, ink), 'body'));
    const paragraph = line('Body text.', 'color/text'); paragraph.name = 'Markdown paragraph';
    const list = box({ dir: 'V', align: 'MIN', gap: num('space/xs') }); list.name = 'Markdown list';
    ['First item', 'Nested item'].forEach((value, depth) => {
      const marker = box({ w: 22, gap: 0, align: 'MIN' }, line(depth ? '◦' : '•', 'color/primary')); marker.name = 'List marker';
      const body = line(value, 'color/text'); body.name = 'List body';
      const row = box({ pad: [0, 0], gap: num('space/sm'), align: 'MIN' }, marker, body);
      row.name = 'Markdown item'; row.paddingLeft = depth * 18; list.appendChild(row);
    });
    return box({ dir: 'V', w: 320, align: 'MIN', gap: num('space/md') }, paragraph, list);
  })());
  // Settled first page; 240px width and blank page contents are caller choices.
  put('SnapStack', (() => {
    const root = box({ w: 240, h: 200 }); root.layoutMode = 'NONE'; root.clipsContent = false;
    const page = box({ w: 240, h: 200 }); page.name = 'Snap page'; root.appendChild(page); page.x = 0; page.y = 0;
    const dot = Math.max(2, sz('bar-thickness') * 0.75), gap = num('space/xs');
    const dots = box({ w: dot, h: dot * 4 + gap }); dots.name = 'Snap indicators'; dots.layoutMode = 'NONE';
    for (let i = 0; i < 2; i++) {
      const marker = bar(dot, dot * (i === 0 ? 3 : 1), 'color/text', dot); marker.name = 'Snap indicator'; marker.opacity = i === 0 ? 0.7 : 0.25;
      dots.appendChild(marker); marker.x = 0; marker.y = i === 0 ? 0 : dot * 3 + gap;
    }
    root.appendChild(dots); dots.x = 240 + gap; dots.y = (200 - dots.height) / 2;
    return root;
  })());
  // Batch two: pickers, tables, palettes, overlays, shells, selectors, effect layers, typography.
  // March 2026, Monday first, selected 12th. Panel paint/title ink remain placeholders:
  // gpui Theme::panel(false) is not exported. The grid uses the Compact control scale.
  const datePickerPreview = (selected = 12) => {
    const cell = ctrl * 0.8, md = num('space/md'), sm = num('space/sm'), half = num('space/xs') / 2;
    const nav = glyph => box({ w: ctrl, h: ctrl, main: 'CENTER', gap: 0 }, gpuiLine(T(glyph, num('font/size/lg'), 'color/text-muted')));
    const title = upper(gpuiLine(themedFont(T('March 2026', num('font/size/lg'), 'color/text'), 'display')));
    const header = box({ w: cell * 7, h: ctrl, main: 'SPACE_BETWEEN', gap: 0 }, nav('‹'), title, nav('›')); header.name = 'Date header';
    const weekdays = box({ gap: 0 }, ...['Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa', 'Su'].map(day => box({ w: cell, main: 'CENTER', gap: 0 }, gpuiLine(T(day, num('font/size/sm'), 'color/text-muted')))));
    weekdays.name = 'Date weekdays';
    const rows = Array.from({ length: 6 }, (_, row) => {
      const days = Array.from({ length: 7 }, (_, col) => {
        const day = row * 7 + col - 5;
        if (day < 1 || day > 31) return box({ w: cell, h: cell, gap: 0 });
        const ink = day === selected ? 'button/primary-idle-fg' : 'button/ghost-idle-fg';
        const slot = box({ w: cell, h: cell, main: 'CENTER', gap: 0 }, gpuiLine(T(String(day), num('font/size/md'), ink)));
        if (day === selected) { const shape = flatShape(cell, cell); paintShape(slot, 'button/primary-idle-bg', 'button/primary-idle-border', shape.cuts, shape.radius); }
        slot.name = `Date day ${day}`; return slot;
      });
      const line = box({ gap: 0 }, ...days); line.name = `Date week ${row + 1}`; return line;
    });
    const grid = box({ dir: 'V', align: 'MIN', gap: half }, ...rows); grid.name = 'Date grid';
    return box({ dir: 'V', align: 'MIN', gap: sm, pad: [md, md], fill: 'color/surface-container', stroke: 'color/border', round: true }, header, weekdays, grid);
  };
  put('DatePicker', datePickerPreview());
  // 24-hour 10:30 example: Material uses a dial; the other designs use steppers.
  // Panel and stepper border paints are placeholders for unexported Theme::panel(false).
  const timePickerPreview = (hour = '10', minute = '30') => {
    const md = num('space/md'), lg = num('space/lg'), sm = num('space/sm'), xs = num('space/xs');
    const panel = { dir: 'V', gap: tonal ? lg : 0, pad: [tonal ? lg : md, tonal ? lg : md], fill: 'color/surface-container', stroke: 'color/border', round: true };
    if (tonal) {
      const readout = (label, active) => {
        const txt = themedFont(T(label, 56, active ? 'color/on-primary' : 'color/text'), 'display');
        const tile = box({ w: 96, h: 80, main: 'CENTER', gap: 0, fill: active ? 'color/primary' : 'color/surface-raised' }, txt);
        tile.cornerRadius = 8; tile.name = `Time ${label}`; return tile;
      };
      const head = box({ gap: xs }, readout(hour, true), T(':', 56), readout(minute, false)); head.name = 'Time readouts';
      const face = box({ w: 256, h: 256, gap: 0 }); face.name = 'Time dial';
      const circle = dot(256, 'color/surface-raised'); face.appendChild(circle); circle.layoutPositioning = 'ABSOLUTE'; circle.x = circle.y = 0;
      // Selector, hand and labels are intentionally schematic; the checker covers dial size/paint only.
      return box(panel, head, face);
    }
    const column = value => {
      const arrow = glyph => box({ w: ctrl, h: ctrl, main: 'CENTER', gap: 0 }, gpuiLine(T(glyph, num('font/size/lg'), 'color/text-muted')));
      const digits = box({ w: ctrl * 1.6, h: ctrl * 1.4, main: 'CENTER', gap: 0, fill: 'color/surface-raised', stroke: 'color/border', round: true }, themedFont(gpuiLine(T(value, num('font/size/xl'))), 'display'));
      digits.name = `Time ${value}`;
      return box({ dir: 'V', gap: xs }, arrow('▲'), digits, arrow('▼'));
    };
    const row = box({ gap: sm }, column(hour), gpuiLine(T(':', num('font/size/xl'))), column(minute)); row.name = 'Time steppers';
    return box(panel, row);
  };
  // Composite panel paint is intentionally omitted: Theme::panel(false) is not exported.
  // March 2026 and the unwrapped range row are fixture choices; controls are at defaults.
  const compositeCalendar = () => { const n = datePickerPreview(null); n.name = 'Composite date'; return n; };
  const compositeTime = () => { const n = timePickerPreview('00', '00'); n.name = 'Composite time'; return n; };
  const compositeCaption = value => { const n = gpuiLine(themedFont(T(value, num('font/size/sm'), 'color/text-muted'), 'body')); n.name = 'Composite caption'; return n; };
  const compositePanel = (...children) => box({ dir: 'V', align: 'MIN', gap: num('space/sm'), pad: [num('space/sm'), num('space/sm')] }, ...children);
  put('DateTimePicker', compositePanel(compositeCalendar(), compositeTime(), compositeCaption('00:00')));
  const rangeTimes = box({ gap: num('space/md'), align: 'MIN' }, ...['Start', 'End'].map(label => {
    const n = box({ dir: 'V', align: 'MIN', gap: num('space/xs') }, compositeCaption(label), compositeTime()); n.name = label + ' time'; return n;
  }));
  rangeTimes.name = 'Range times';
  put('DateTimeRangePicker', compositePanel(compositeCalendar(), rangeTimes, compositeCaption('pick the start day, then the end day')));
  put('TimePicker', timePickerPreview());
  put('DataTable', tablePreview(true));
  put('Command', box({ dir: 'V', align: 'MIN', w: 360, fill: 'color/surface-container', stroke: 'color/border', round: true, gap: 0 }, box({ w: 360, h: 48, pad: [16, 0], gap: 12, stroke: 'color/border' }, ico('search', 18, 'color/text-muted'), T('Type a command…', 14, 'color/text-muted')), ...['Open file|⌘ O', 'Save|⌘ S', 'Settings|⌘ ,'].map((r, i) => { const [a, b] = r.split('|'); return box({ w: 360, h: 40, pad: [16, 0], main: 'SPACE_BETWEEN', fill: i === 0 ? 'color/selection' : null }, T(a, 14), T(b, 12, 'color/text-muted')); })));
  // Open palette, no commands: transparent card and input placeholder omit unexported surface/field details.
  put('CommandPalette', (() => {
    const md = num('space/md'), width = sz('dialog-width');
    const input = box({ w: width - 2 * md, h: ctrl, gap: 0 }); input.name = 'Palette input slot';
    const empty = box({ w: width - 2 * md, pad: [md, md], gap: 0, align: 'MIN' }, gpuiLine(themedFont(T('No matching commands', num('font/size/md'), 'color/text-muted'), 'body'))); empty.name = 'Palette empty';
    return box({ dir: 'V', align: 'MIN', w: width, pad: [md, md], gap: num('space/sm') }, input, empty);
  })());
  put('ContextMenu', overlayMenuPanel(['Open', 'Rename', 'Delete']));
  // Submenus delegate to Menu with 80% of the parent width, at least 160px. This is
  // the child panel for the default 220px parent; placement/parent trigger are not drawn.
  put('Menu submenu panel preview', overlayMenuPanel(['First', 'Second'], 176));
  put('HoverCard', popupPreview('Hover content', 260));
  put('FullScreenDialog', sheetLayoutPreview('full'));
  // The panel is an example viewport (240×200), not a fixed gpui drawer width. The embedded
  // NavigationDrawer has exported geometry; row ink/selection and the scrim are not exported.
  put('ModalDrawer', (() => {
    const w = Math.min(240, num('nav/drawer-max-width')), h = 200, pad = num('nav/container-padding');
    const panel = box({ dir: 'V', align: 'MIN', w, h, pad: [pad, pad], gap: num('nav/item-gap'), fill: tonalLook ? 'color/surface-container-low' : 'color/surface' },
      ...['Inbox', 'Starred', 'Sent'].map(s => box({ w: w - 2 * pad, h: num('nav/item-height'), pad: [num('nav/item-padding'), 0], gap: num('nav/item-content-gap') }, T(s, num('font/size/md'), 'color/text-muted'))));
    if (tonalLook) {
      const radius = roleShape('sidesheet', w, h).radius;
      panel.topRightRadius = panel.bottomRightRadius = radius;
      panel.topLeftRadius = panel.bottomLeftRadius = 0;
    }
    return panel;
  })());
  // Settled wide, uncollapsed shell; 800×240 viewport with caller-supplied empty slots.
  put('ResponsiveShell', (() => {
    const root = box({ w: 800, h: 240 }); root.layoutMode = 'NONE';
    const side = box({ w: 220, h: 240 }); side.name = 'Shell sidebar'; root.appendChild(side); side.x = side.y = 0;
    const content = box({ w: 580, h: 240 }); content.name = 'Shell content'; root.appendChild(content); content.x = 220; content.y = 0;
    return root;
  })());
  // Narrow 360×240 examples: the 48px menu height is a placeholder for inherited text metrics.
  // Surface, scrim and close control are deliberately omitted; open drawer is an overlay.
  const narrowShellPreview = (open) => {
    const width = 360, height = 240, barHeight = 48, pad = num('space/md'), iconSize = sz('icon-sm');
    const root = box({ w: width, h: height }); root.layoutMode = 'NONE';
    const bar = box({ w: width, h: barHeight }); bar.name = 'Shell menu'; bar.layoutMode = 'NONE'; root.appendChild(bar);
    const icon = ico('menu', iconSize, 'color/text'); icon.name = 'Shell menu icon'; bar.appendChild(icon); icon.x = pad; icon.y = (barHeight - iconSize) / 2;
    const content = box({ w: width, h: height - barHeight }); content.name = 'Shell content'; root.appendChild(content); content.x = 0; content.y = barHeight;
    if (open) {
      const overlay = box({ w: width, h: height }); overlay.name = 'Shell overlay'; overlay.layoutMode = 'NONE'; root.appendChild(overlay); overlay.x = overlay.y = 0;
      const side = box({ w: 220, h: height }); side.name = 'Shell drawer'; overlay.appendChild(side); side.x = side.y = 0;
      const backdrop = box({ w: width - 220, h: height }); backdrop.name = 'Shell backdrop'; overlay.appendChild(backdrop); backdrop.x = 220; backdrop.y = 0;
    }
    return root;
  };
  put('ResponsiveShell / Narrow closed', narrowShellPreview(false));
  put('ResponsiveShell / Narrow open', narrowShellPreview(true));
  // Closed, empty, docked SearchView; caller input is an unpainted schematic slot.
  put('SearchView', (() => {
    const tonal = num('look/tonal'), width = 320, pad = tonal ? num('space/md') : 0;
    const gap = num(tonal ? 'space/md' : 'space/sm');
    const iconSize = tonal ? sz('icon') : num('font/size/md') * 1.1;
    const icon = ico('search', iconSize, tonal ? 'color/on-surface' : 'color/text-muted'); icon.name = 'Search icon';
    const input = box({ w: width - 2 * pad - gap - iconSize, h: ctrl, gap: 0 }); input.name = 'Search input slot';
    const head = box({ w: width, h: tonal ? 56 : ctrl, pad: [pad, 0], gap }, icon, input); head.name = 'Search head';
    return box({ dir: 'V', w: width, align: 'MIN', gap: 0 }, head);
  })());
  // SelectOption is data, not a widget: preview two idle unselected rows, without a popup.
  // 200px row width is an example; the row height is a minimum, not a fixed height.
  put('SelectOption', box({ dir: 'V', align: 'MIN', w: 200, gap: num('space/xs') / 2 }, ...['Beta', 'Gamma'].map(s => {
    const label = gpuiLine(themedFont(T(s, num('font/size/md'), 'kit/row-off-fg'), 'body')); label.name = 'Option label';
    const row = box({ w: 200, h: Math.max(menuMinHeight, label.height + num('space/xs')), pad: [num('space/md'), num('space/xs') / 2], gap: num('space/sm'), fill: 'kit/row-off-bg' }, label);
    row.name = 'Idle option preview';
    return row;
  })));
  // Highlighted, unselected Select row: source uses selected row paint but no selection marker.
  // Width is an example; selected outlines are not exported.
  put('SelectOption highlighted preview', (() => {
    const label = gpuiLine(themedFont(T('Alpha', num('font/size/md'), 'color/text'), 'body')); label.name = 'Option label';
    return box({ w: 200, h: Math.max(menuMinHeight, label.height + num('space/xs')), pad: [num('space/md'), num('space/xs') / 2], gap: num('space/sm'), fill: 'kit/row-on-bg' }, label);
  })());
  // Closed selected Select wrappers. Width is illustrative; DesignSystemSelector's first-family
  // swatches can differ from the active mode, so its current-mode colours are placeholders.
  const themeSelectPreview = (caption) => {
    const width = 300, h = ctrl, gap = num('space/sm'), size = sz('legend-swatch') * 1.2;
    const field = box({ w: width, h, gap: 0 });
    const shape = roleShape('input', width, h);
    paintShape(field, 'kit/select-bg', 'kit/select-border', shape.cuts, shape.radius);
    const inset = shape.cuts.some(x => x > 0) ? 0 : num('shape/border-width');
    const text = gpuiLine(themedFont(T(caption, num('font/size/md'), 'color/text'), 'body')); text.name = 'Selected label';
    field.appendChild(text); text.layoutPositioning = 'ABSOLUTE'; text.x = gap + inset; text.y = (h - text.height) / 2;
    const arrow = ico('chevron_down', sz('icon-sm'), 'color/text-muted'); arrow.name = 'Chevron';
    field.appendChild(arrow); arrow.layoutPositioning = 'ABSOLUTE'; arrow.x = width - gap - inset - arrow.width; arrow.y = (h - arrow.height) / 2;
    const rowGap = num('space/xs') / 2;
    const swatches = box({ gap: rowGap }, ...['background','primary','secondary','accent'].map(role => {
      const swatch = box({ w: size, h: size, gap: 0 }); swatch.name = 'Swatch';
      const swatchShape = flatShape(size, size);
      if (!swatchShape.cuts.some(x => x > 0)) swatchShape.radius = Math.min(num('shape/radius'), size / 4);
      paintShape(swatch, `color/${role}`, 'color/border-strong', swatchShape.cuts, swatchShape.radius);
      return swatch;
    }));
    swatches.name = 'Swatches'; field.appendChild(swatches); swatches.layoutPositioning = 'ABSOLUTE';
    swatches.x = arrow.x - gap - swatches.width; swatches.y = (h - swatches.height) / 2;
    return field;
  };
  const exampleThemeName = { cyberpunk: 'Cyberpunk · Yellow', dodai: 'Dodai · Light', material: 'Material 3 · Light', neobrutalism: 'Neo-Brutalism · Blue', swiss: 'Swiss Technical · Mono' }[sys];
  put('ThemeSelector', themeSelectPreview(exampleThemeName));
  // Example registry of three themes, first active. 20 px Button padding is a placeholder.
  put('ThemeSwitcherBar', box({ gap: num('space/sm') }, ...['Theme A', 'Theme B', 'Theme C'].map((s, i) => {
    const variant = i === 0 ? 'primary' : 'outline';
    const label = upper(gpuiLine(themedFont(T(s, num('font/size/md'), `button/${variant}-idle-fg`), 'body'))); label.name = 'Theme label';
    const btn = box({ h: ctrl, pad: [20, 0], gap: 0, fill: `button/${variant}-idle-bg` }, label); btn.name = 'Theme button'; return btn;
  })));
  put('DesignSystemSelector', themeSelectPreview({ cyberpunk: 'Cyberpunk', dodai: 'Dodai', material: 'Material', neobrutalism: 'Neobrutalism', swiss: 'Swiss Technical' }[sys]));
  // Static 50% Knob: progress arcs only; toggle-derived body and tick paints are unexported.
  put('Knob', (() => {
    const g = box({ w: 72, h: 72 }); g.layoutMode = 'NONE';
    const arc = (name, ink, end) => {
      const n = figma.createEllipse(); n.name = name; n.resize(70, 70); n.fills = [];
      bindStroke(n, ink); n.strokeWeight = 6.48; n.strokeAlign = 'INSIDE';
      n.arcData = { startingAngle: 3 * Math.PI / 4, endingAngle: end, innerRadius: 0 };
      g.appendChild(n); n.x = n.y = 1;
    };
    arc('Knob track', 'kit/progress-track', 9 * Math.PI / 4);
    arc('Knob value', 'kit/progress-fill', 3 * Math.PI / 2);
    return g;
  })());
  // Fresh stopped default timer; toned ring paint and buttons are schematic placeholders.
  put('Timer', (() => {
    const dial = box({ w: 160, h: 160, gap: 0 }); dial.name = 'Timer dial'; dial.layoutMode = 'NONE';
    const arc = figma.createEllipse(); arc.name = 'Timer ring'; arc.resize(160, 160); arc.fills = []; bindStroke(arc, 'color/info'); arc.strokeWeight = 7; arc.strokeAlign = 'INSIDE'; dial.appendChild(arc); arc.x = arc.y = 0;
    const readout = gpuiLine(themedFont(T('01:00', 32, 'color/text'), 'display')); readout.name = 'Timer readout'; dial.appendChild(readout); readout.x = (160 - readout.width) / 2; readout.y = (160 - readout.height) / 2;
    const controls = box({ gap: num('space/sm') }, ...['−1 min', 'Start', 'Reset', '+1 min'].map(s => { const t = upper(gpuiLine(themedFont(T(s, num('font/size/md'), 'color/text'), 'body'))); const b = box({ h: num('shape/control-height'), pad: [20, 0], gap: 0 }, t); b.name = 'Timer control'; return b; })); controls.name = 'Timer controls';
    return box({ dir: 'V', gap: num('space/md') }, dial, controls);
  })());
  // Fresh TapTempo: controls and mixed beat-light paints remain schematic placeholders.
  put('TapTempo', (() => {
    const value = gpuiLine(themedFont(T('—', num('font/size/xxl') * 1.8, 'color/text'), 'display')); value.name = 'Tempo value';
    const unit = box({ pad: [0, 0], gap: 0 }, gpuiLine(T('BPM', num('font/size/md'), 'color/text-muted'))); unit.name = 'Tempo unit'; unit.paddingBottom = 8;
    const readout = box({ gap: num('space/sm'), align: 'MAX' }, value, unit); readout.name = 'Tempo readout';
    const note = gpuiLine(T('Tap along with the beat', num('font/size/sm'), 'color/text-muted')); note.name = 'Tempo note';
    const lights = box({ gap: num('space/sm') }, ...Array.from({ length: 4 }, () => dot(22, 'color/border'))); lights.name = 'Tempo lights';
    const control = (label, tap = false) => { const t = upper(gpuiLine(T(label, num('font/size/md'), 'color/text'))); const b = box({ w: tap ? 120 : undefined, h: tap ? 56 : num('shape/control-height'), pad: [20, 0], gap: 0 }, t); b.name = 'Tempo control'; return b; };
    const first = box({ gap: num('space/sm') }, control('−1'), control('Tap', true), control('+1')); first.name = 'Tempo main controls';
    const second = box({ gap: num('space/sm') }, control('Play'), control('Reset')); second.name = 'Tempo secondary controls';
    return box({ dir: 'V', gap: num('space/md') }, readout, note, lights, first, second);
  })());
  put('Activity feed', box({ dir: 'V', align: 'MIN', gap: 0, w: 300 }, ...['New release|2m', 'Build passed|1h'].map((r) => { const [a, b] = r.split('|'); return box({ w: 300, h: 52, gap: 12, stroke: 'color/border' }, dot(10, 'color/primary'), T(a, 14), T(b, 12, 'color/text-muted')); })));
  // gpui Panel uses lg padding and sm gaps. Panel background/border/title paints are unexported;
  // the existing surface, border and muted title inks are preview placeholders, not theme recipes.
  put('Panel', box({ dir: 'V', align: 'MIN', w: 240, h: 160, pad: [num('space/lg')], fill: 'color/surface', stroke: 'color/border', round: true, gap: num('space/sm') },
    upper(gpuiLine(themedFont(T('Panel', num('font/size/sm'), 'color/text-muted'), 'display'))),
    gpuiLine(themedFont(T('Container surface', num('font/size/md'), 'color/text'), 'body'))));
  // SplitPane's width is a caller choice; 0.5 ratio, 200px height and sm inset are gpui defaults.
  put('SplitPane', (() => {
    const width = 320, height = 200, inset = num('space/sm'), handleWidth = sz('bar-thickness');
    const root = box({ w: width, h: height }); root.layoutMode = 'NONE';
    const pane = (name, w) => { const p = box({ w, h: height, pad: [inset], gap: 0, align: 'MIN' }); p.name = name; p.clipsContent = true; return p; };
    const first = pane('First pane', width / 2), second = pane('Second pane', width / 2 - handleWidth);
    const handle = box({ w: handleWidth, h: height, gap: 0 }); handle.name = 'Split handle';
    const shape = flatShape(handleWidth, height); paintShape(handle, 'color/border-strong', null, shape.cuts, shape.radius);
    root.appendChild(first); root.appendChild(handle); root.appendChild(second);
    first.x = 0; first.y = 0; handle.x = width / 2; handle.y = 0; second.x = width / 2 + handleWidth; second.y = 0;
    return root;
  })());
  // A non-overflowing default-height ScrollArea: children are caller-supplied; no scrollbar is shown.
  put('ScrollArea', (() => {
    const root = box({ w: 200, h: 240, gap: 0 }); root.layoutMode = 'NONE'; root.clipsContent = true;
    const view = box({ dir: 'V', align: 'MIN', w: 200, h: 240, gap: 0 },
      ...['Row one', 'Row two', 'Row three'].map(s => gpuiLine(T(s, num('font/size/md'), 'color/text'))));
    view.name = 'Scroll viewport'; view.clipsContent = true; root.appendChild(view); view.x = view.y = 0;
    return root;
  })());
  put('ScrollSpy', box({ dir: 'V', align: 'MIN', gap: 4 }, ...['Intro', 'Usage', 'API'].map((s, i) => box({ gap: 8 }, bar(2, 18, i === 1 ? 'color/primary' : 'color/outline-variant', 1), T(s, 14, i === 1 ? 'color/text' : 'color/text-muted')))));
  // IconBadge wraps any supplied child and anchors the count badge -6px from its top and right.
  put('IconBadge', (() => {
    const g = box({ w: 40, h: 40 }); g.layoutMode = 'NONE'; g.clipsContent = false;
    const child = box({ w: 40, h: 40, main: 'CENTER', gap: 0 }, ico('heart', 22)); child.name = 'Badge child'; g.appendChild(child);
    const b = box({ h: sz('badge-min'), pad: [sz('chip-pad'), 0], main: 'CENTER', gap: 0 }, T('3', num('font/size/xs'), 'kit/count-danger-fg'));
    b.name = 'Count badge'; b.minWidth = sz('badge-min');
    const shape = flatShape(b.width, b.height); paintShape(b, 'kit/count-danger-bg', 'kit/count-danger-border', shape.cuts, shape.radius);
    g.appendChild(b); b.x = 40 + 6 - b.width; b.y = -6;
    return g;
  })());
  // Caller-chosen square Fill marker on the second of three equal 80x40 example items.
  // gpui SelectionTrack measures caller-provided item bounds and paints the supplied marker there.
  put('SelectionTrack/Marker', (() => {
    const row = box({ w: 240, h: 40, gap: 0 }); row.layoutMode = 'NONE';
    const mark = box({ w: 80, h: 40, fill: 'color/primary', gap: 0 }); mark.name = 'Track fill marker';
    row.appendChild(mark); mark.x = 80; mark.y = 0;
    for (let i = 0; i < 3; i++) {
      const slot = box({ w: 80, h: 40, gap: 0 }); slot.name = `Track item ${i + 1}`;
      row.appendChild(slot); slot.x = 80 * i; slot.y = 0;
    }
    return row;
  })());
  put('Shimmer', box({ w: 200, h: 24, round: 6, fill: 'color/surface-container-highest' }, bar(60, 24, 'color/surface-container-high', 6)));
  // Uncontained LoadingIndicator at phase 0: the gpui canvas samples a 12-lobed outline 72 times.
  put('LoadingIndicator', (() => {
    const side = sz('touch-target');
    const g = box({ w: side, h: side, gap: 0 }); g.layoutMode = 'NONE';
    const radius = 19 / 1.1, extent = radius * 1.08;
    const pts = Array.from({ length: 72 }, (_, i) => {
      const a = i * 2 * Math.PI / 72, r = radius * (1 + 0.08 * Math.cos(12 * a));
      return [extent + r * Math.cos(a), extent + r * Math.sin(a)];
    });
    const shape = figma.createVector(); shape.name = 'Loading phase 0';
    shape.vectorPaths = [{ windingRule: 'NONZERO', data: pts.map(([x, y], i) => `${i ? 'L' : 'M'} ${x} ${y}`).join(' ') + ' Z' }];
    bindFill(shape, 'color/primary'); shape.strokes = []; g.appendChild(shape);
    shape.x = (side - shape.width) / 2; shape.y = (side - shape.height) / 2;
    return g;
  })());
  // Effect layers (the full-surface effects the showcase applies over an app).
  put('FrostLayer', (() => { const g = box({ w: 220, h: 110, round: true }); g.layoutMode = 'NONE'; g.clipsContent = true; const a = bar(220, 110, 'color/primary-container', 0); g.appendChild(a); const d1 = dot(60, 'color/secondary'); g.appendChild(d1); d1.x = 30; d1.y = 30; const pane = figma.createRectangle(); pane.resize(140, 70); pane.cornerRadius = 12; bindFill(pane, 'color/surface'); pane.fills = pane.fills.map((p) => ({ ...p, opacity: 0.5 })); pane.effects = [{ type: 'BACKGROUND_BLUR', radius: 16, visible: true }]; g.appendChild(pane); pane.x = 40; pane.y = 20; return g; })());
  put('GlowLayer', (() => { const g = box({ w: 160, h: 80, main: 'CENTER', fill: 'color/surface', stroke: 'color/primary', round: true }, T('Glow', 16, 'color/primary')); g.effects = [{ type: 'DROP_SHADOW', color: { r: 0.2, g: 0.8, b: 1, a: 0.25 }, offset: { x: 0, y: 0 }, radius: 6, spread: 0, visible: true, blendMode: 'NORMAL' }]; return g; })());
  // A 160 x 80 caller-sized scanline overlay; paint is a placeholder for unexported effects.scanline.
  put('Scanlines', (() => {
    const g = box({ w: 160, h: 80, gap: 0 }); g.layoutMode = 'NONE'; g.clipsContent = true;
    if (v('effect/scanlines').valuesByMode[collection.defaultModeId] === 'on') {
      for (let y = 0; y < 80; y += 3) { const l = bar(160, 1, 'color/text', 0); l.name = 'Scanline placeholder'; g.appendChild(l); l.x = 0; l.y = y; }
    }
    return g;
  })());
  // FrostedScene panel geometry only: mesh, crop, tint and blur are deliberately omitted.
  put('FrostedScene', (() => {
    const g = box({ w: 220, h: 110, gap: 0 }); g.layoutMode = 'NONE'; g.clipsContent = true;
    const pane = box({ w: 120, h: 60, gap: 0 }); pane.name = 'Scene panel'; pane.layoutMode = 'NONE'; pane.cornerRadius = num('space/md');
    g.appendChild(pane); pane.x = 50; pane.y = 25;
    const content = box({ w: 120, h: 60, pad: [num('space/md'), num('space/md')], gap: 0 }); content.name = 'Scene content';
    pane.appendChild(content); content.x = 0; content.y = 0;
    return g;
  })());
  // Typography.
  put('Heading / Text / Label', box({ dir: 'V', align: 'MIN', gap: 0 },
    gpuiLine(upper(themedFont(T('Heading', num('font/size/xl')), 'display'))),
    // BodyMedium role metrics are not exported; sm is a placeholder for this Text example.
    gpuiLine(themedFont(T('Body text', num('font/size/sm')), 'body')),
    gpuiLine(upper(themedFont(T('Label', num('font/size/sm'), 'color/text'), 'body'))),
    gpuiLine(themedFont(T('Mono 0x2A', num('font/size/sm')), 'mono'))));
  // Three caller-selected icons with gpui Icon's default 16 px size and text colour.
  put('Icon', box({ gap: 12 }, ico('heart'), ico('star'), ico('check')));
  // TreeItem and TreeRow are data; preview them as enabled, unselected TreeView rows.
  const treeEventPreview = (entries) => {
    const w = 220, icon = num('size/icon-sm'), sm = num('space/sm'), xs = num('space/xs');
    const tree = box({ dir: 'V', align: 'MIN', w, gap: 0 });
    for (const [label, depth, glyphName] of entries) {
      const row = box({ w, h: ctrl * 0.8, gap: 0, fill: 'kit/row-off-bg' }); row.name = 'Preview tree row';
      const slot = box({ w: icon, h: icon, gap: 0 }); slot.name = 'Preview chevron slot';
      if (glyphName) slot.appendChild(ico(glyphName, icon, 'color/text-muted'));
      row.appendChild(slot); slot.layoutPositioning = 'ABSOLUTE'; slot.x = sm + depth * 16; slot.y = (row.height - icon) / 2;
      const title = gpuiLine(themedFont(T(label, num('font/size/md'), 'color/text'), 'body')); title.name = 'Preview tree label';
      row.appendChild(title); title.layoutPositioning = 'ABSOLUTE'; title.x = slot.x + icon + xs; title.y = (row.height - title.height) / 2;
      tree.appendChild(row);
    }
    return tree;
  };
  put('TreeItem / TreeRow', treeEventPreview([['Folder', 0, 'chevron_down'], ['file.txt', 1, null]]));
  put('NavigationItem', navRow('Home', true, 200, true));
  // Idle row geometry only; navigation-state paints and text roles are not exported.
  put('NavigationItem / idle preview', navRow('Home', false, 200, true));
  put('MenuItem', menuRow('Copy', 200, '⌘ C'));
  // TimelineEvent is data; preview one default Info event in Timeline, with no optional time/detail.
  put('TimelineEvent', (() => {
    const md = num('space/md');
    const label = upper(gpuiLine(themedFont(T('Shipped', num('font/size/md'), 'color/text'), 'body'))); label.name = 'Preview event title';
    const body = box({ dir: 'V', align: 'MIN', gap: 0 }, label); body.name = 'Preview event body'; body.paddingLeft = 12 + md; body.paddingBottom = md;
    const row = box({ align: 'MIN', gap: 0 }, body);
    const mark = box({ w: 12, h: 12, gap: 0 }); mark.name = 'Preview event marker';
    const shape = flatShape(12, 12); paintShape(mark, 'color/info', null, shape.cuts, shape.radius);
    row.appendChild(mark); mark.layoutPositioning = 'ABSOLUTE'; mark.x = mark.y = 0;
    const rail = bar(2, Math.max(0.01, row.height - 12), 'color/background', 0); rail.name = 'Preview event rail';
    row.appendChild(rail); rail.layoutPositioning = 'ABSOLUTE'; rail.x = 5; rail.y = 12;
    return row;
  })());
  // SelectionMarker is gpui track configuration, not a standalone checkmark widget: preview a
  // caller-specified square Fill marker in one 80x40 item instead of inventing checkbox geometry.
  put('SelectionMarker', (() => {
    const item = box({ w: 80, h: 40, gap: 0 }); item.layoutMode = 'NONE';
    const mark = box({ w: 80, h: 40, fill: 'color/primary', gap: 0 }); mark.name = 'Fill marker preview';
    item.appendChild(mark); mark.x = 0; mark.y = 0;
    return item;
  })());
  put('Pagination (compact)', box({ gap: 12 }, ico('chevron_left', 18), T('3 / 12', 14), ico('chevron_right', 18)));
  put('Mono / Muted', box({ dir: 'V', align: 'MIN', gap: 0 },
    gpuiLine(themedFont(T('fn main()', num('font/size/sm')), 'mono')),
    gpuiLine(themedFont(T('muted caption', num('font/size/sm'), 'color/text-muted'), 'body'))));
  // States of the interactive parts: default, hover (state layer), focus (ring), error, disabled.
  const layer = (n) => { const o = figma.createRectangle(); o.resize(n.width, n.height); bindFill(o, 'color/text'); o.opacity = 0.08; n.layoutMode === 'NONE' || n.appendChild(o); o.layoutPositioning = 'ABSOLUTE'; o.x = 0; o.y = 0; return n; };
  const dim = (n) => { n.opacity = 0.38; return n; };
  const stateRow = (name, mk) => put(`${name} states`, box({ dir: 'V', align: 'MIN', gap: 10 }, ...['Default', 'Hover', 'Focus', 'Disabled'].map((st) => box({ gap: 12 }, box({ w: 64 }, T(st, 11, 'color/text-muted')), mk(st)))));
  stateRow('Field', (st) => { const f = field(st === 'Focus' ? 'Typing' : 'Placeholder', 200, st !== 'Focus', { stroke: st === 'Focus' ? 'color/primary' : 'color/outline', sw: st === 'Focus' ? 2 : 1 }); if (st === 'Hover') layer(f); return st === 'Disabled' ? dim(f) : f; });
  stateRow('Field (error)', (st) => { const f = field(st === 'Disabled' ? 'Disabled' : 'Invalid value', 200, false, { stroke: st === 'Disabled' ? 'color/outline' : 'color/danger', sw: st === 'Focus' ? 2 : 1 }); if (st === 'Hover') layer(f); return st === 'Disabled' ? dim(f) : f; });
  stateRow('Chip', (st) => { const c = box({ h: sz('chip-height'), pad: [sz('chip-pad'), 0], stroke: st === 'Focus' ? 'color/primary' : 'color/border', sw: st === 'Focus' ? 2 : 1, round: true, fill: st === 'Hover' ? 'color/surface-container-high' : null }, T('Filter', 14, 'color/text-muted')); return st === 'Disabled' ? dim(c) : c; });
  stateRow('List item', (st) => { const c = box({ w: 240, h: 48, pad: [16, 0], round: 8, stroke: st === 'Focus' ? 'color/primary' : null, sw: 2, fill: st === 'Hover' ? 'color/surface-container-high' : null }, T('List item', 14)); return st === 'Disabled' ? dim(c) : c; });
  stateRow('Toggle', (st) => { const on = st === 'Focus'; const w = sz('switch-track-w'), h = sz('switch-track-h'); const g = box({ w, h }); g.layoutMode = 'NONE'; const t = bar(w, h, on ? 'color/primary' : 'color/surface-container-highest'); bindStroke(t, 'color/outline'); g.appendChild(t); const d = on ? sz('switch-handle-on') : sz('switch-handle-off'); const k = dot(st === 'Hover' ? d + 4 : d, on ? 'color/on-primary' : 'color/outline'); g.appendChild(k); k.x = on ? w - d - (h - d) / 2 : (h - d) / 2; k.y = (h - k.height) / 2; return st === 'Disabled' ? dim(g) : g; });
  stateRow('Checkbox', (st) => { const n = sz('selection-box'); const g = box({ w: n, h: n, main: 'CENTER', stroke: st === 'Focus' ? 'color/primary' : 'color/outline', sw: st === 'Focus' ? 2 : 1, round: 4, fill: st === 'Hover' ? 'color/surface-container-high' : null }); return st === 'Disabled' ? dim(g) : g; });
  stateRow('Icon button', (st) => { const c = box({ w: sz('touch-target'), h: sz('touch-target'), main: 'CENTER', round: 999, stroke: st === 'Focus' ? 'color/primary' : null, sw: 2, fill: st === 'Hover' ? 'color/surface-container-high' : null }, ico('heart', 18)); return st === 'Disabled' ? dim(c) : c; });
  // Components added with the gizmo, dialogs and trees of the toolkits.
  // Explicit camera yaw=0, pitch=0; positions follow GizmoLayout and Basis::from_orbit.
  put('AxisGizmo', (() => {
    const side = 130, c = side / 2, reach = side * 0.29, ballSize = side * 0.2;
    const ringSize = side * 0.14, stemSize = Math.max(side * 0.03, 3), border = Math.max(num('shape/border-width'), 1);
    const g = box({ w: side, h: side }); g.layoutMode = 'NONE'; g.clipsContent = false;
    const disc = dot(side, 'color/surface'); disc.name = 'Gizmo disc'; bindStroke(disc, 'color/border-strong'); disc.strokeWeight = border;
    disc.fills = disc.fills.map(p => ({ ...p, opacity: (p.opacity ?? 1) * 0.72 }));
    disc.strokes = disc.strokes.map(p => ({ ...p, opacity: (p.opacity ?? 1) * 0.9 })); g.appendChild(disc);
    // The projected ±Y stems have zero length at this camera, so only three stems are drawn.
    for (const [name, x, y, w, h, color, alpha] of [
      ['+X', c, c - stemSize / 2, reach, stemSize, 'color/danger', 1],
      ['+Z', c - stemSize / 2, c - reach, stemSize, reach, 'color/primary', 1],
      ['-X', c - reach, c - stemSize / 2, reach, stemSize, 'color/danger', 0.55],
    ]) {
      const stem = bar(w, h, color, 0); stem.name = 'Gizmo stem ' + name;
      if (alpha !== 1) stem.fills = stem.fills.map(p => ({ ...p, opacity: (p.opacity ?? 1) * alpha }));
      g.appendChild(stem); stem.x = x; stem.y = y;
    }
    // Sorted back-to-front for this basis: +Y, +X, +Z, -X, -Y.
    for (const [name, x, y, color, positive] of [
      ['+Y', c, c, 'color/success', true], ['+X', c + reach, c, 'color/danger', true],
      ['+Z', c, c - reach, 'color/primary', true], ['-X', c - reach, c, 'color/danger', false],
      ['-Y', c, c, 'color/success', false],
    ]) {
      const d = positive ? ballSize : ringSize, b = dot(d, color); b.name = 'Gizmo axis ' + name;
      if (!positive) { b.fills = []; bindStroke(b, color); b.strokeWeight = Math.max(d * 0.17, 2); }
      g.appendChild(b); b.x = x - d / 2; b.y = y - d / 2;
      if (positive) { // t.on(axis colour) is not exported; label ink is a placeholder.
        const t = T(name[1], d * 0.55, 'color/text'); t.name = 'Gizmo label ' + name;
        g.appendChild(t); t.x = x - t.width / 2; t.y = y - t.height / 2;
      }
    }
    const hd = side * 0.23, hc = c - c * Math.SQRT1_2;
    const home = dot(hd, 'color/surface-raised'); home.name = 'Gizmo home'; bindStroke(home, 'color/border'); home.strokeWeight = border;
    home.fills = home.fills.map(p => ({ ...p, opacity: (p.opacity ?? 1) * 0.85 })); g.appendChild(home); home.x = hc - hd / 2; home.y = hc - hd / 2;
    const icon = ico('home', hd * 0.55, 'color/text'); icon.name = 'Gizmo home icon'; g.appendChild(icon); icon.x = hc - icon.width / 2; icon.y = hc - icon.height / 2;
    return g;
  })());
  // DialogCard is the card already checked on the Feedback page; clone it, without a modal scrim.
  put('DialogCard', dlg.clone());
  // Open FabMenu: Secondary extended FAB paints and all button shapes remain schematic.
  put('FabMenu', (() => {
    const side = tonal ? 56 : ctrl * 1.2, iconSize = tonal ? 24 : side * 0.42;
    const actions = [['image', 'Photo'], ['file', 'File']].map(([iconName, label]) => {
      const icon = ico(iconName, iconSize, 'color/text'); icon.name = 'Action icon';
      const text = gpuiLine(upper(themedFont(T(label, num('font/size/md'), 'color/text'), 'body'))); text.name = 'Action label';
      const action = box({ h: side, gap: num('space/sm'), fill: 'color/surface-raised' }, icon, text);
      action.paddingLeft = num('space/md'); action.paddingRight = num('space/lg'); action.name = 'Menu action';
      return action;
    });
    const close = ico('close', iconSize, 'kit/fab-fg'); close.name = 'Menu close icon';
    const main = box({ w: side, h: side, gap: 0, main: 'CENTER', fill: 'kit/fab-bg' }, close); main.name = 'Menu main';
    return box({ dir: 'V', align: 'MAX', gap: num('space/sm') + 2 }, ...actions, main);
  })());
  // Unfocused InputBox with caller-supplied text; 260px is an example width.
  put('InputBox', (() => {
    const w = 260, node = box({ w, h: ctrl, gap: 0 });
    const shape = roleShape('input', w, ctrl);
    paintShape(node, 'kit/select-bg', 'kit/select-border', shape.cuts, shape.radius);
    const label = gpuiLine(themedFont(T('120.00', num('font/size/md'), 'kit/select-fg'), 'body')); label.name = 'InputBox child';
    node.appendChild(label); label.layoutPositioning = 'ABSOLUTE';
    label.x = num('space/sm') + (shape.cuts.some(x => x > 0) ? 0 : num('shape/border-width'));
    label.y = (ctrl - label.height) / 2;
    return node;
  })());
  put('ListItem', listRow('Selected row', true));
  // ProgressBar at 140/220, with separate track and fill as in gpui bar()/m3_bar().
  put('ProgressBar', (() => {
    const w = 220, active = 140, h = tonalLook ? 4 : sz('bar-thickness');
    const root = box({ w, h, gap: 0 });
    if (tonalLook) {
      const fill = bar(active, h, 'kit/progress-fill'); fill.name = 'Fill';
      const track = bar(w - active - 4, h, 'kit/progress-track'); track.name = 'Track';
      const stop = dot(4, 'kit/progress-fill'); stop.name = 'Stop';
      for (const [part, x] of [[fill, 0], [track, active + 4], [stop, w - 4]]) {
        root.appendChild(part); part.layoutPositioning = 'ABSOLUTE'; part.x = x; part.y = 0;
      }
    } else {
      const part = (name, width, ink, edge) => {
        const node = box({ w: width, h, gap: 0 }); node.name = name;
        const shape = flatShape(width, h); paintShape(node, ink, edge, shape.cuts, shape.radius);
        root.appendChild(node); node.layoutPositioning = 'ABSOLUTE'; node.x = node.y = 0;
      };
      part('Track', w, 'kit/progress-track', 'kit/progress-border');
      part('Fill', active, 'kit/progress-fill', null);
      for (let i = 1; i < num('look/progress-segments'); i++) {
        const segment = bar(3, h, 'kit/progress-track', 0); segment.name = `Segment ${i}`;
        root.appendChild(segment); segment.layoutPositioning = 'ABSOLUTE'; segment.x = w * i / num('look/progress-segments'); segment.y = 0;
      }
    }
    return root;
  })());
  put('Tag', box({ gap: 8 }, ...[['info', 'Info'], ['success', 'Done'], ['warning', 'Wait'], ['danger', 'Error']].map(([r, s]) => {
    const tag = box({ pad: [num('space/sm'), num('space/xs') / 2], fill: `color/${r}` }, gpuiLine(upper(themedFont(T(s, num('font/size/xs'), `color/on-${r}-solid`), 'body'))));
    const shape = roleShape('tag', tag.width, tag.height);
    paintShape(tag, `color/${r}`, null, shape.cuts, shape.radius);
    return tag;
  })));
  put('TreeNavigation', treeEventPreview([['Designs', 0, 'chevron_down'], ['Dodai', 1, null], ['Material', 1, null], ['Settings', 0, 'chevron_right']]));
  // Column is configuration, not a standalone widget: preview a default unsorted, non-last
  // DataTable header cell at its initial 140px width. The parent header supplies its background.
  put('Column', (() => {
    const w = 140, h = ctrl * 0.85, gripWidth = sz('bar-thickness');
    const cell = box({ w, h, gap: 0, fill: 'color/surface-raised' }); cell.layoutMode = 'NONE';
    const label = upper(gpuiLine(themedFont(T('Name', num('font/size/sm'), 'color/text-muted'), 'body')));
    label.name = 'Column label'; cell.appendChild(label); label.x = num('space/xs'); label.y = (h - label.height) / 2;
    const grip = bar(1, h - 10, 'color/border-strong', 0); grip.name = 'Column resize grip';
    cell.appendChild(grip); grip.x = w - 3; grip.y = 5;
    // The full draggable hit area has bar-thickness width; it is transparent and not visual ink.
    const hit = box({ w: gripWidth, h, gap: 0 }); hit.name = 'Column grip hit area'; hit.layoutMode = 'NONE';
    cell.appendChild(hit); hit.x = w - gripWidth; hit.y = 0;
    return cell;
  })());
  bg0.resize(1320, ky + krow + 160);
  parts2.push(`Components×${kcount}`);

  // --- Icons: every IconId of this design's pack (the one gpui resolves for it), as vectors painted
  // with the text colour variable. Dodai and Material share the Material Symbols pack.
  const iconPage = figma.createPage();
  iconPage.name = `${label} / Icons`;
  figma.currentPage = iconPage;
  const drawIcons = (page, list, cols, cellW, cellH, y0) => {
    list.forEach((ic, i) => {
      const node = figma.createNodeFromSvg(ic.svg);
      node.name = ic.id;
      paintIcon(node, ic.svg.includes('fill="none"'));
      page.appendChild(node);
      node.x = (i % cols) * cellW + (cellW - 24) / 2;
      node.y = y0 + Math.floor(i / cols) * cellH;
      const cap = text(ic.id.length > 14 ? ic.id.slice(0, 13) + '…' : ic.id, 9, 'color/text-muted');
      page.appendChild(cap);
      cap.x = (i % cols) * cellW + Math.max(0, (cellW - cap.width) / 2);
      cap.y = node.y + 30;
    });
  };
  const iconGround = figma.createRectangle();
  iconGround.name = 'Ground';
  iconGround.resize(20 * 96 + 40, Math.ceil(ICONS[packName].length / 20) * 56 + 40);
  iconGround.x = -20;
  iconGround.y = -20;
  bindFill(iconGround, 'color/background');
  iconPage.appendChild(iconGround);
  drawIcons(iconPage, ICONS[packName], 20, 96, 56, 0);
  const iconCount = ICONS[packName].length;

  // --- Symbols: the dashboard symbol groups (vehicle, medical, military, industrial, aviation).
  const symPage = figma.createPage();
  symPage.name = `${label} / Symbols`;
  figma.currentPage = symPage;
  const groupsOf = [...new Set(ICONS.symbols.map((x) => x.group))];
  const symRows = groupsOf.map((g) => Math.ceil(ICONS.symbols.filter((x) => x.group === g).length / 16));
  const symGround = figma.createRectangle();
  symGround.name = 'Ground';
  symGround.resize(16 * 96 + 40, symRows.reduce((a, r) => a + r * 56 + 56, 0) + 20);
  symGround.x = -20;
  symGround.y = -20;
  bindFill(symGround, 'color/background');
  symPage.appendChild(symGround);
  let symY = 0;
  groupsOf.forEach((g, gi) => {
    const h = text(g[0].toUpperCase() + g.slice(1), 18, 'color/text');
    symPage.appendChild(h);
    h.y = symY;
    drawIcons(symPage, ICONS.symbols.filter((x) => x.group === g), 16, 96, 56, symY + 32);
    symY += symRows[gi] * 56 + 56;
  });

  // --- Surfaces & glass: the design's frosted glass (tint, blur, saturation over the showcase
  // backdrop), and every texture and effect it owns, as the vectors the web toolkits draw.
  const SF = SURFACES[sys];
  const sfPage = figma.createPage();
  sfPage.name = `${label} / Surfaces & glass`;
  figma.currentPage = sfPage;
  const b64 = (s) => {
    const T = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
    const out = [];
    let acc = 0, bits = 0;
    for (const ch of s) {
      if (ch === '=') break;
      acc = (acc << 6) | T.indexOf(ch);
      bits += 6;
      if (bits >= 8) { bits -= 8; out.push((acc >> bits) & 255); }
    }
    return new Uint8Array(out);
  };
  const hexRgba = (h) => ({ r: parseInt(h.slice(1, 3), 16) / 255, g: parseInt(h.slice(3, 5), 16) / 255, b: parseInt(h.slice(5, 7), 16) / 255, a: h.length > 7 ? parseInt(h.slice(7, 9), 16) / 255 : 1 });
  const perRow = 6, tw = 160, th2 = 64, gapX = 40, gapY = 56;
  const rowsFor = (n) => Math.ceil(n / perRow);
  const sfH = 140 + 330 + 400 + 100 + (rowsFor(SF.textures.length) + rowsFor(SF.effects.length)) * (th2 + gapY) + 160;
  const sfGround = figma.createRectangle();
  sfGround.name = 'Ground';
  sfGround.resize(Math.max(perRow * (tw + gapX), 3 * 520) + 40, sfH);
  sfGround.x = -20;
  sfGround.y = -20;
  bindFill(sfGround, 'color/background');
  sfPage.appendChild(sfGround);
  const heading = (s, y) => { const t = text(s, 20, 'color/text'); sfPage.appendChild(t); t.x = 0; t.y = y; };
  heading('Frosted glass', 0);
  const note = text(`tint ${SF.frost.tint}  ·  blur ${SF.frost.blur}px  ·  saturation ${SF.frost.saturation}` + (SF.frost.edge ? `  ·  edge ${SF.frost.edge[0]} ${SF.frost.edge[1]}px` : ''), 12, 'color/text-muted');
  sfPage.appendChild(note);
  note.x = 0;
  note.y = 32;
  const scene = figma.createImage(b64(SF.scene));
  const glasses = [];
  const pics = [0, SF.frost.blur / 2, SF.frost.blur].map((blur, i) => {
    const px = i * 520;
    const pic = figma.createRectangle();
    pic.name = 'Backdrop';
    pic.resize(480, 270);
    pic.fills = [{ type: 'IMAGE', imageHash: scene.hash, scaleMode: 'FILL' }];
    sfPage.appendChild(pic);
    pic.x = px;
    pic.y = 64;
    // The glass is baked (blur, saturation and tint, by the same code the toolkits run): the
    // backdrop blur effect is not drawn by every renderer, a picture is.
    const glass = figma.createFrame();
    glass.name = `Glass blur ${blur}px`;
    glass.layoutMode = 'NONE';
    glass.resize(280, 140);
    glass.clipsContent = true;
    bind(glass, 'cornerRadius', 'shape/radius');
    glass.fills = [];
    const baked = figma.createRectangle();
    baked.name = 'Blurred backdrop';
    baked.resize(480, 270);
    baked.fills = [{ type: 'IMAGE', imageHash: figma.createImage(b64(SF.panes[i].png)).hash, scaleMode: 'FILL' }];
    glass.appendChild(baked);
    baked.x = -100;
    baked.y = -66;
    if (SF.frost.edge) { glass.strokes = [{ type: 'SOLID', color: hexRgba(SF.frost.edge[0]) }]; glass.strokeWeight = SF.frost.edge[1]; }
    else { bindStroke(glass, 'color/border'); }
    const label = figma.createFrame();
    label.layoutMode = 'VERTICAL';
    label.fills = [];
    label.paddingLeft = label.paddingRight = label.paddingTop = label.paddingBottom = 16;
    label.itemSpacing = 6;
    label.appendChild(text('Glass', 18, 'color/text'));
    label.appendChild(text(`blur ${blur}px`, 13, 'color/text-muted'));
    glass.appendChild(label);
    sfPage.appendChild(glass);
    glass.x = px + 100;
    glass.y = 130;
    glasses.push(glass);
    return pic;
  });
  // Translucency: the one choice of how see-through a surface is (Translucency::Solid, Clear,
  // Frosted in dodai-fx). Solid and Clear are plain fills; Frosted is the glass above.
  const ty0 = 64 + 270 + 40;
  heading('Translucency', ty0);
  const tnote = text('Solid: the fill as designed  ·  Clear: the fill at an opacity, nothing blurred  ·  Frosted: see-through fill over a blurred backdrop', 12, 'color/text-muted');
  sfPage.appendChild(tnote);
  tnote.x = 0;
  tnote.y = ty0 + 32;
  [['Solid', 1], ['Clear', 0.6], ['Frosted', null]].forEach(([name, op], i) => {
    const px = i * 520;
    const pic = figma.createRectangle();
    pic.name = `Backdrop ${name}`;
    pic.resize(480, 270);
    pic.fills = [{ type: 'IMAGE', imageHash: scene.hash, scaleMode: 'FILL' }];
    sfPage.appendChild(pic);
    pic.x = px;
    pic.y = ty0 + 64;
    let card;
    if (op === null) {
      card = glasses[2].clone();
      card.name = 'Frosted';
    } else {
      card = figma.createFrame();
      card.name = name;
      card.resize(280, 140);
      bind(card, 'cornerRadius', 'shape/radius');
      bindFill(card, 'color/surface-raised');
      bindStroke(card, 'color/border');
      card.opacity = op;
      const l = text(name, 18, 'color/text');
      card.appendChild(l);
      l.x = 16;
      l.y = 16;
    }
    sfPage.appendChild(card);
    card.x = px + 100;
    card.y = ty0 + 64 + 130;
  });
  let sfY = ty0 + 64 + 270 + 56;
  const tiles = (title, list) => {
    heading(title, sfY);
    sfY += 40;
    list.forEach((it, i) => {
      const x = (i % perRow) * (tw + gapX);
      const y = sfY + Math.floor(i / perRow) * (th2 + gapY);
      const f = figma.createFrame();
      f.name = it.name;
      f.resize(tw, th2);
      f.clipsContent = true;
      bind(f, 'cornerRadius', 'shape/radius');
      bindFill(f, 'color/surface');
      bindStroke(f, 'color/border');
      const svg = figma.createNodeFromSvg(it.svg);
      svg.fills = [];
      f.appendChild(svg);
      svg.x = 0;
      svg.y = 0;
      sfPage.appendChild(f);
      f.x = x;
      f.y = y;
      const cap = text(it.name, 11, 'color/text-muted');
      sfPage.appendChild(cap);
      cap.x = x;
      cap.y = y + th2 + 8;
    });
    sfY += rowsFor(list.length) * (th2 + gapY) + 24;
  };
  tiles(`Textures (${SF.textures.length})`, SF.textures);
  tiles(`Effects (${SF.effects.length})`, SF.effects);

  // --- Shaders: a thumbnail of every shader of the catalogue (rendered on the GPU by the same
  // code every toolkit runs), grouped by family. Generators and post effects (over the family's
  // default source) in the family's palette.
  const SHADERS = SHADERS_BY[sys];
  const shPage = figma.createPage();
  shPage.name = `${label} / Shaders`;
  figma.currentPage = shPage;
  const shFamilies = [...new Set(SHADERS.map((x) => x.family))];
  const shCols = 6, shW = 192, shH = 108, shGapX = 40, shGapY = 64;
  const shHeight = shFamilies.reduce((a, f) => a + 56 + Math.ceil(SHADERS.filter((x) => x.family === f).length / shCols) * (shH + shGapY), 0) + 60;
  const shGround = figma.createRectangle();
  shGround.name = 'Ground';
  shGround.resize(shCols * (shW + shGapX) + 40, shHeight);
  shGround.x = -20;
  shGround.y = -20;
  bindFill(shGround, 'color/background');
  shPage.appendChild(shGround);
  let shY = 0;
  for (const fam of shFamilies) {
    const list = SHADERS.filter((x) => x.family === fam);
    const hd = text(`${fam} (${list.length})`, 20, 'color/text');
    shPage.appendChild(hd);
    hd.x = 0;
    hd.y = shY;
    shY += 44;
    list.forEach((sh, i) => {
      const x = (i % shCols) * (shW + shGapX);
      const y = shY + Math.floor(i / shCols) * (shH + shGapY);
      const img = figma.createImage(b64(sh.png));
      const tile = figma.createRectangle();
      tile.name = sh.id;
      tile.resize(shW, shH);
      bind(tile, 'cornerRadius', 'shape/radius');
      tile.fills = [{ type: 'IMAGE', imageHash: img.hash, scaleMode: 'FILL' }];
      bindStroke(tile, 'color/border');
      shPage.appendChild(tile);
      tile.x = x;
      tile.y = y;
      const cap = text(sh.name.length > 26 ? sh.name.slice(0, 25) + '…' : sh.name, 12, 'color/text');
      shPage.appendChild(cap);
      cap.x = x;
      cap.y = y + shH + 8;
      const kind = text(sh.kind, 10, 'color/text-muted');
      shPage.appendChild(kind);
      kind.x = x;
      kind.y = y + shH + 26;
    });
    shY += Math.ceil(list.length / shCols) * (shH + shGapY) + 12;
  }

  // --- Behaviour: the components that draw nothing themselves, each with what it does (the first
  // paragraph of its gpui doc comment) and the toolkits that have it.
  const bePage = figma.createPage();
  bePage.name = `${label} / Behaviour`;
  figma.currentPage = bePage;
  const beList = CATALOG.components.filter((c) => c.behaviour);
  const beGround = figma.createRectangle();
  beGround.name = 'Ground';
  beGround.resize(960, beList.length * 112 + 120);
  beGround.x = -20;
  beGround.y = -20;
  bindFill(beGround, 'color/background');
  bePage.appendChild(beGround);
  const beHead = text('Components with no visual of their own', 22, 'color/text');
  bePage.appendChild(beHead);
  let beY = 48;
  for (const c of beList) {
    cover(c.name);
    const row = figma.createFrame();
    row.name = c.name;
    row.layoutMode = 'VERTICAL';
    row.itemSpacing = 6;
    row.paddingLeft = row.paddingRight = row.paddingTop = row.paddingBottom = 16;
    row.resize(920, 96);
    row.primaryAxisSizingMode = 'AUTO';
    row.counterAxisSizingMode = 'FIXED';
    row.cornerRadius = 8;
    bindFill(row, 'color/surface');
    bindStroke(row, 'color/border');
    row.appendChild(text(c.name, 16, 'color/text'));
    const doc = text(c.doc || '-', 13, 'color/text-muted');
    doc.textAutoResize = 'HEIGHT';
    doc.resize(880, doc.height);
    row.appendChild(doc);
    row.appendChild(text(`toolkits: ${c.toolkits.join(', ')}`, 11, 'color/text-muted'));
    bePage.appendChild(row);
    row.y = beY;
    beY += row.height + 12;
  }
  beGround.resize(960, beY + 40);

  // --- Motion: the duration scale, every easing curve, every entry effect and the overscroll
  // feels, drawn from the same data every toolkit animates from (dist/design/motion.json).
  const moPage = figma.createPage();
  moPage.name = `${label} / Motion`;
  figma.currentPage = moPage;
  const moGround = figma.createRectangle();
  moGround.name = 'Ground';
  moGround.x = -20;
  moGround.y = -20;
  bindFill(moGround, 'color/background');
  moPage.appendChild(moGround);
  let my = 0;
  const mhead = (str) => { const h = text(str, 20, 'color/text'); moPage.appendChild(h); h.x = 0; h.y = my; my += 40; };
  const mrect = (w, h, fill, r = 0) => { const e = figma.createRectangle(); e.resize(w, h); e.cornerRadius = r; bindFill(e, fill); return e; };
  const mcurve = (fr, pts, stroke) => {
    const vec = figma.createVector();
    vec.vectorPaths = [{ windingRule: 'NONE', data: 'M' + pts.map((q) => `${q[0].toFixed(1)} ${q[1].toFixed(1)}`).join(' L ') }];
    vec.fills = [];
    bindStroke(vec, stroke);
    vec.strokeWeight = 2;
    vec.strokeCap = 'ROUND';
    vec.strokeJoin = 'ROUND';
    fr.appendChild(vec);
  };
  mhead('Duration scale (ms)');
  MOTION.durations.forEach((d) => {
    const lbl = text(d.name, 12, 'color/text-muted');
    moPage.appendChild(lbl); lbl.x = 0; lbl.y = my;
    const b = mrect(d.ms * 0.6, 14, 'color/primary', 3);
    moPage.appendChild(b); b.x = 110; b.y = my + 1;
    const t = text(`${d.ms}`, 12, 'color/text');
    moPage.appendChild(t); t.x = 110 + d.ms * 0.6 + 8; t.y = my;
    my += 22;
  });
  my += 28;
  mhead('Easing curves (progress over time; the faint lines are 0 and 1)');
  const cw = 170, chh = 110, lo = -0.35, hi = 1.45;
  const py = (val) => (1 - (val - lo) / (hi - lo)) * chh;
  MOTION.easings.forEach((e, i) => {
    const x = (i % 6) * 220, y = my + Math.floor(i / 6) * 190;
    const fr = figma.createFrame();
    fr.name = e.name;
    fr.layoutMode = 'NONE';
    fr.resize(cw, chh);
    bindFill(fr, 'color/surface');
    bindStroke(fr, 'color/border');
    moPage.appendChild(fr);
    fr.x = x; fr.y = y;
    for (const lvl of [0, 1]) { const l = mrect(cw, 1, 'color/outline-variant'); fr.appendChild(l); l.y = py(lvl); }
    mcurve(fr, e.points.map((val, k) => [(k / (e.points.length - 1)) * cw, py(val)]), 'color/primary');
    const cap = text(e.name, 12, 'color/text'); moPage.appendChild(cap); cap.x = x; cap.y = y + chh + 8;
    const grp = text(e.group, 10, 'color/text-muted'); moPage.appendChild(grp); grp.x = x; grp.y = y + chh + 26;
  });
  my += Math.ceil(MOTION.easings.length / 6) * 190 + 20;
  mhead('Entry effects (progress 0, 25, 50, 75 and 100 %: opacity and offset)');
  MOTION.entries.forEach((en) => {
    const lbl = text(en.name, 13, 'color/text'); moPage.appendChild(lbl); lbl.x = 0; lbl.y = my + 22;
    en.frames.forEach(([o, dx, dy], k) => {
      const cell = figma.createFrame();
      cell.layoutMode = 'NONE';
      cell.resize(110, 70);
      bindFill(cell, 'color/surface');
      bindStroke(cell, 'color/border');
      moPage.appendChild(cell);
      cell.x = 170 + k * 124; cell.y = my;
      const ghost = mrect(56, 30, 'color/surface', 6);
      bindStroke(ghost, 'color/outline-variant');
      cell.appendChild(ghost); ghost.x = 27; ghost.y = 20;
      const body = mrect(56, 30, 'color/primary-container', 6);
      body.opacity = Math.max(0, Math.min(1, o));
      cell.appendChild(body); body.x = 27 + dx; body.y = 20 + dy;
    });
    my += 86;
  });
  my += 24;
  mhead('Overscroll: the spring back after a pull (offset in px, 60 frames)');
  MOTION.overscroll.forEach((f, i) => {
    const x = i * 460;
    const fr = figma.createFrame();
    fr.name = f.name;
    fr.layoutMode = 'NONE';
    fr.resize(420, 120);
    bindFill(fr, 'color/surface');
    bindStroke(fr, 'color/border');
    moPage.appendChild(fr);
    fr.x = x; fr.y = my;
    const top = Math.max(...f.release.map(Math.abs)) || 1;
    const lvl = mrect(420, 1, 'color/outline-variant');
    fr.appendChild(lvl); lvl.y = 90;
    mcurve(fr, f.release.map((val, k) => [(k / (f.release.length - 1)) * 420, 90 - (val / top) * 80]), 'color/primary');
    const cap = text(`${f.name}: max ${f.max} px, stiffness ${f.stiffness}, damping ${f.damping}`, 12, 'color/text-muted');
    moPage.appendChild(cap); cap.x = x; cap.y = my + 128;
  });
  my += 170;
  moGround.resize(6 * 220 + 40, my + 40);

  // --- Foundations: type scale, spacing, radius and the design's own shape.
  figma.currentPage = foundations;
  const scale = figma.createFrame();
  scale.name = 'Type, space, shape';
  scale.layoutMode = 'VERTICAL';
  scale.itemSpacing = 16;
  scale.paddingLeft = scale.paddingRight = scale.paddingTop = scale.paddingBottom = 24;
  bindFill(scale, 'color/background');
  scale.x = 0;
  scale.y = 640;
  for (const n of ['xxl', 'xl', 'lg', 'md', 'sm', 'xs']) {
    const t = text(`Display ${n} — The quick brown fox`, num(`font/size/${n}`), 'color/text');
    scale.appendChild(t);
  }
  for (const n of ['xs', 'sm', 'md', 'lg', 'xl']) {
    const bar = figma.createRectangle();
    bar.name = `space/${n}`;
    bar.resize(num(`space/${n}`) * 4, 12);
    bindFill(bar, 'color/primary');
    scale.appendChild(bar);
  }
  const rad = figma.createRectangle();
  rad.name = 'shape/radius';
  rad.resize(160, 80);
  bind(rad, 'cornerRadius', 'shape/radius');
  bindFill(rad, 'color/surface-raised');
  bindStroke(rad, 'color/border-strong');
  scale.appendChild(rad);
  scale.primaryAxisSizingMode = 'AUTO';
  scale.counterAxisSizingMode = 'AUTO';
  foundations.appendChild(scale);

  // Scalar tokens of the system at its default mode: shape, motion, effect, size.
  const scalars = figma.createFrame();
  scalars.name = 'Tokens';
  scalars.layoutMode = 'VERTICAL';
  scalars.itemSpacing = 4;
  scalars.paddingLeft = scalars.paddingRight = scalars.paddingTop = scalars.paddingBottom = 24;
  bindFill(scalars, 'color/background');
  scalars.x = 700;
  scalars.y = 640;
  for (const x of inBase) {
    if (!/^(shape|motion|effect|size|font\/label)/.test(x.name)) continue;
    const val = x.valuesByMode[collection.defaultModeId];
    const hex = (c) => '#' + [c.r, c.g, c.b].map((n) => Math.round(n * 255).toString(16).padStart(2, '0')).join('') + (c.a < 1 ? Math.round(c.a * 255).toString(16).padStart(2, '0') : '');
    const shown = typeof val === 'object' && val !== null ? (val.r !== undefined ? hex(val) : val.value !== undefined ? `${val.value}${val.unit ?? ''}` : JSON.stringify(val)) : String(val);
    scalars.appendChild(text(`${x.name}  ${shown}`, 12, 'color/text-muted'));
  }
  scalars.primaryAxisSizingMode = 'AUTO';
  scalars.counterAxisSizingMode = 'AUTO';
  foundations.appendChild(scalars);

  // --- Charts: every chart of the Charts page, drawn from the showcase model's own plots
  // (dist/plots/<system>.json), so the design shows what each toolkit paints. Tile backgrounds
  // and captions are bound to the variables; the shapes carry the default theme's resolved colours.
  const charts = figma.createPage();
  charts.name = `${label} / Charts`;
  figma.currentPage = charts;
  const solid = (hex) => {
    const n = (i) => parseInt(hex.slice(i, i + 2), 16) / 255;
    return { type: 'SOLID', color: { r: n(1), g: n(3), b: n(5) }, opacity: hex.length > 7 ? n(7) : 1 };
  };
  const path = (pts, close) => 'M' + pts.map((q) => `${q[0]} ${q[1]}`).join(' L ') + (close ? ' Z' : '');
  const board = figma.createFrame();
  board.name = 'Charts';
  board.layoutMode = 'HORIZONTAL';
  board.layoutWrap = 'WRAP';
  board.itemSpacing = 24;
  board.counterAxisSpacing = 24;
  board.paddingLeft = board.paddingRight = board.paddingTop = board.paddingBottom = 24;
  bindFill(board, 'color/background');
  board.resize(1800, 100);
  board.layoutSizingVertical = 'HUG';
  let drawn = 0;
  for (const plot of PLOTS[sys] ?? []) {
    const tile = figma.createFrame();
    tile.name = `${plot.section} / ${plot.title || 'chart'}`;
    tile.layoutMode = 'VERTICAL';
    tile.itemSpacing = 8;
    tile.counterAxisSizingMode = 'AUTO';
    tile.primaryAxisSizingMode = 'AUTO';
    tile.fills = [];
    const box = figma.createFrame();
    box.name = 'plot';
    box.resize(plot.w, plot.h);
    bindFill(box, 'color/surface');
    box.clipsContent = true;
    box.layoutMode = 'NONE';
    for (const f of plot.fills) {
      if (f.points.length < 3) continue;
      const vec = figma.createVector();
      vec.vectorPaths = [{ windingRule: 'NONZERO', data: path(f.points, true) }];
      vec.fills = [solid(f.color)];
      vec.strokes = [];
      box.appendChild(vec);
    }
    for (const l of plot.lines) {
      if (l.points.length < 2) continue;
      const vec = figma.createVector();
      vec.vectorPaths = [{ windingRule: 'NONE', data: path(l.points, false) }];
      vec.fills = [];
      vec.strokes = [solid(l.color)];
      vec.strokeWeight = l.width;
      vec.strokeCap = l.dash > 0 ? 'NONE' : 'ROUND';
      vec.strokeJoin = 'ROUND';
      if (l.dash > 0) vec.dashPattern = [l.dash, l.dash];
      box.appendChild(vec);
    }
    // Chart text, placed by its anchor (the box is the plot's own size: no auto layout).
    for (const l of plot.texts ?? []) {
      const tx = figma.createText();
      tx.fontName = { family: 'Inter', style: 'Regular' };
      tx.fontSize = l.size;
      tx.characters = l.text;
      tx.fills = [solid(l.color)];
      const x = l.anchor === 'start' ? l.x : l.anchor === 'middle' ? l.x - tx.width / 2 : l.x - tx.width;
      tx.x = x;
      tx.y = l.y - tx.height / 2;
      box.appendChild(tx);
    }
    tile.appendChild(box);
    tile.appendChild(text(plot.title || plot.section, 12, 'color/text-muted'));
    board.appendChild(tile);
    drawn += 1;
  }
  charts.appendChild(board);
  // Every catalog component has a frame or a Behaviour row; every icon the frames use exists.
  for (const n of parts2) cover(n);
  for (const k of kits.keys()) cover(k);
  cover('Button');
  const absent = CATALOG.components.map((c) => c.name).filter((n) => !covered.has(n.toLowerCase()));
  if (absent.length) throw new Error(`${sys}: catalog components with no frame in the design: ${absent.join(', ')}`);
  if (missingIcons.size) throw new Error(`${sys}: icons the spec uses are not in the ${packName} pack: ${[...missingIcons].join(', ')}`);
  return { roles: roles.length, buttonVariants: comps.length, kitFamilies: kits.size, controls: parts2.length, charts: drawn, icons: iconCount, symbols: ICONS.symbols.length, textures: SF.textures.length, effects: SF.effects.length, shaders: SHADERS.length };


}

const report = {};
const names = collections.map((c) => c.name).sort();
for (const sys of names) report[sys] = buildSystem(sys, sys[0].toUpperCase() + sys.slice(1));
use(names[0]);

// --- Catalog: every component and the toolkits that have it.
const catalog = firstPage;
figma.currentPage = catalog;
catalog.name = 'Catalog';
catalog.children.forEach((c) => c.remove());
const grid = figma.createFrame();
grid.name = 'Components';
grid.layoutMode = 'HORIZONTAL';
grid.layoutWrap = 'WRAP';
grid.itemSpacing = 12;
grid.counterAxisSpacing = 12;
grid.paddingLeft = grid.paddingRight = grid.paddingTop = grid.paddingBottom = 24;
grid.resize(1400, 100);
grid.layoutSizingVertical = 'HUG';
bindFill(grid, 'color/background');
for (const c of CATALOG.components) {
  const card = figma.createFrame();
  card.name = c.name;
  card.layoutMode = 'VERTICAL';
  card.itemSpacing = 6;
  card.paddingLeft = card.paddingRight = card.paddingTop = card.paddingBottom = 12;
  card.resize(200, 80);
  card.cornerRadius = 8;
  bindFill(card, 'color/surface');
  bindStroke(card, 'color/border');
  card.appendChild(text(c.name, 15, 'color/text'));
  card.appendChild(text(`${c.toolkits.length}/${CATALOG.toolkits.length}: ${c.toolkits.join(', ')}`, 11, 'color/text-muted'));
  grid.appendChild(card);
}
catalog.appendChild(grid);
return { systems: report, components: CATALOG.components.length, themeFonts: FONT_SYSTEM ? { system: FONT_SYSTEM, ...selectedFonts } : null };
