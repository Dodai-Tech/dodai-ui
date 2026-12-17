// Executed inside OpenPencil after the build, and against mock nodes in the script tests.
// gpui's Chip at rest (dodai-gpui data.rs, `Chip::build`):
// - colours: `Theme::chip` (= `Kit::Chip{selected}`, hover off): fill, label ink and outline are the
//   exported `kit/chip-{on,off}-{bg,fg,border}`. The outline is `shape/border-width` wide, drawn inside, and
//   drawn when some mode has an opaque one.
// - height: `t.scale(Scale::Dense)` = `shape/control-height` × 0.7, or 32 px in tonal designs (`look/tonal`).
// - width: hugs the label, with `spacing.md` on each side, nothing above or below, and `spacing.sm` between
//   parts. The label is `font/size/sm` with the phi line height, or the tonal `LabelLarge` style of
//   `material/spec.rs` (14 px, 20 px line, 0.1 px tracking).
// - shape: tonal designs use the role table (`shape/chip-corner-*`, the largest round corner, a cut clamped
//   like `Clip::outline`); the others use the flat shape (chamfered corners cut by min(chamfer, min(w, h)/3),
//   a rounded shape is a pill at half the height, a square shape has none).
// Not checked: the tonal label weight (500, no face loaded), the scanline texture gpui draws over filled
// shapes, the hover state, and the flat shape's per-mode decision (`shape/radius` 0 in Neo-Brutalism's paper
// modes makes gpui square; this fixture reads the default mode). See docs/DESIGN.md.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
const PHI_LINE = (1 + Math.sqrt(5)) * 50;
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find((c) => c.name.toLowerCase() === system.toLowerCase());
  const variable = (name) => vars.find((v) => v.variableCollectionId === collection?.id && v.name === name);
  const value = (name) => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find((p) => p.name === `${system} / Feedback`);
  const chips = page?.children.find((n) => n.name === 'Chip')?.children || [];
  const bound = (node, ref, paints) => Boolean(ref) && node[paints]?.[0]?.boundVariables?.color?.id === ref.id;
  const near = (a, b) => typeof a === 'number' && Math.abs(a - b) < 0.01;
  const tonal = value('look/tonal') === true;
  const expectedHeight = tonal ? 32 : value('shape/control-height') * 0.7;
  // The expected shape of a `w`×`h` chip: cut sizes clockwise from top-left (0 = square) and the radius.
  const shapeOf = (w, h) => {
    if (tonal) {
      const parts = ['tl', 'tr', 'br', 'bl'].map((q) => String(value(`shape/chip-corner-${q}`)).split(':'));
      const cuts = parts.map(([kind, size]) => (kind === 'cut' ? Math.min(Number(size), Math.min(w, h) / 3) : 0));
      if (cuts.some((cut) => cut > 0)) return { cuts, radius: 0 };
      const round = Math.max(0, ...parts.filter(([kind]) => kind === 'round').map(([, size]) => Number(size)));
      return { cuts: [0, 0, 0, 0], radius: Math.min(round, h / 2) };
    }
    const chamfer = value('shape/chamfer');
    const corners = String(value('shape/chamfered-corners'));
    if (chamfer > 0 && corners.includes('1')) {
      const cut = Math.min(chamfer, Math.min(w, h) / 3);
      return { cuts: [0, 1, 2, 3].map((i) => (corners[i] === '1' ? cut : 0)), radius: 0 };
    }
    return { cuts: [0, 0, 0, 0], radius: value('shape/radius') > 0 ? h / 2 : 0 };
  };
  const ok = (chip) => {
    const state = chip.name === 'Selected=true' ? 'on' : chip.name === 'Selected=false' ? 'off' : '?';
    const bg = variable(`kit/chip-${state}-bg`);
    const fg = variable(`kit/chip-${state}-fg`);
    const edge = variable(`kit/chip-${state}-border`);
    const outlined = Object.values(edge?.valuesByMode || {}).some((x) => x.a > 0);
    const label = chip.children.find((n) => n.type === 'TEXT');
    const { width: w, height: h } = chip;
    const sized = near(h, expectedHeight) && chip.layoutSizingHorizontal === 'HUG' &&
      chip.layoutSizingVertical === 'FIXED' && chip.itemSpacing === value('space/sm') &&
      chip.paddingLeft === value('space/md') && chip.paddingRight === value('space/md') &&
      chip.paddingTop === 0 && chip.paddingBottom === 0;
    const lineOk = tonal
      ? label?.lineHeight?.unit === 'PIXELS' && near(label.lineHeight.value, 20)
      : label?.lineHeight?.unit === 'PERCENT' && near(label.lineHeight.value, PHI_LINE);
    const labelOk = Boolean(label) && label.characters === 'Filter' &&
      label.textCase === (value('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL') &&
      near(label.fontSize, tonal ? 14 : value('font/size/sm')) && lineOk &&
      near(label.letterSpacing?.value, tonal ? 0.1 : 0) && bound(label, fg, 'fills');
    if (!sized || !labelOk) return false;
    // The painted shape: the cut polygon of a chamfered design, otherwise the chip frame itself.
    const want = shapeOf(w, h);
    let shape = chip;
    if (want.cuts.some((cut) => cut > 0)) {
      // Compare the coordinates, not the path text: the engine writes the same path without spaces.
      const [tl, tr, br, bl] = want.cuts;
      const coords = [tl, 0, w - tr, 0, w, tr, w, h - br, w - br, h, bl, h, 0, h - bl, 0, tl];
      shape = chip.children.find((n) => n.type === 'VECTOR');
      const got = (shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || chip.cornerRadius !== 0 || chip.fills.length !== 0 || !near(shape.width, w) ||
          !near(shape.height, h) || got.length !== coords.length || !coords.every((x, i) => near(got[i], x))) return false;
    } else if (chip.children.some((n) => n.type === 'VECTOR') || !near(chip.cornerRadius, want.radius)) {
      return false;
    }
    if (!bound(shape, bg, 'fills')) return false;
    if (outlined) {
      return bound(shape, edge, 'strokes') && near(shape.strokeWeight, value('shape/border-width')) &&
        shape.strokeAlign === 'INSIDE';
    }
    return shape.strokes.length === 0;
  };
  if (chips.length !== 2 || !chips.every(ok)) {
    errors.push(`${system}: Chip height, hug, padding, label, shape or colours differ from gpui's chip at rest`);
  }
}
return errors;
