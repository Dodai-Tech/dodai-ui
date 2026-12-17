// Executed inside OpenPencil after the build, and against mock nodes in the script tests.
// gpui's Badge (dodai-gpui data.rs, `Badge::build` with `badge_style` = `Theme::badge`): a label at
// `font/size/xs`, `min_w(size/badge-min)` and `px(size/chip-pad)` around it (the width hugs the label),
// height `size/badge-min`. Fill, label ink and outline are the exported `kit/count-<tone>-{bg,fg,border}`
// (`Kit::Count` = `Theme::badge`). The outline is `shape/border-width` wide and drawn inside the shape,
// and no outline is drawn unless some mode has an opaque one. The shape is `shaped(&t.shape)`: a chamfered shape cuts
// its chamfered corners by min(chamfer, min(w,h)/3), a rounded shape is a pill at half its height, a
// square shape has no corner. This does not check glow (not exported) or font metrics.
// Shape decisions read the default mode: Neo-Brutalism's paper modes have radius 0 (gpui draws those
// badges square), which this literal pill does not follow. Documented in docs/DESIGN.md.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find((c) => c.name.toLowerCase() === system.toLowerCase());
  const variable = (name) => vars.find((v) => v.variableCollectionId === collection?.id && v.name === name);
  const value = (name) => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find((p) => p.name === `${system} / Feedback`);
  const tones = page?.children.find((n) => n.name === 'Badge')?.children || [];
  const badgeMin = value('size/badge-min');
  const chipPad = value('size/chip-pad');
  const borderWidth = value('shape/border-width');
  const chamfer = value('shape/chamfer');
  const corners = String(value('shape/chamfered-corners'));
  const radius = value('shape/radius');
  const chamfered = chamfer > 0 && corners.includes('1');
  const bound = (node, ref, paints) => Boolean(ref) && node[paints]?.[0]?.boundVariables?.color?.id === ref.id;
  const ok = (tone) => {
    const name = tone.name.replace('Tone=', '').toLowerCase();
    const bg = variable(`kit/count-${name}-bg`);
    const fg = variable(`kit/count-${name}-fg`);
    const edge = variable(`kit/count-${name}-border`);
    // Outlined when any mode has an opaque outline (the same rule as build.js `hasOutline`).
    const outlined = Object.values(edge?.valuesByMode || {}).some((x) => x.a > 0);
    const { width: w, height: h } = tone;
    const label = tone.children.find((n) => n.type === 'TEXT');
    const sized = h === badgeMin && tone.layoutSizingHorizontal === 'HUG' && tone.minWidth === badgeMin &&
      tone.paddingLeft === chipPad && tone.paddingRight === chipPad;
    const labelOk = Boolean(label) && label.characters === '12' && label.fontSize === value('font/size/xs') &&
      bound(label, fg, 'fills');
    if (!sized || !labelOk) return false;
    // The painted shape: the cut polygon of a chamfered design, otherwise the badge frame itself.
    let shape = tone;
    if (chamfered) {
      // Compare the coordinates, not the path text: the engine writes the same path without spaces.
      const cut = Math.min(chamfer, Math.min(w, h) / 3);
      const [tl, tr, br, bl] = [0, 1, 2, 3].map((i) => (corners[i] === '1' ? cut : 0));
      const want = [tl, 0, w - tr, 0, w, tr, w, h - br, w - br, h, bl, h, 0, h - bl, 0, tl];
      shape = tone.children.find((n) => n.type === 'VECTOR');
      const got = (shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || tone.cornerRadius !== 0 || tone.fills.length !== 0 ||
          Math.abs(shape.width - w) >= 0.01 || Math.abs(shape.height - h) >= 0.01 ||
          got.length !== want.length || !want.every((x, i) => Math.abs(x - got[i]) < 0.01)) return false;
    } else if (tone.children.some((n) => n.type === 'VECTOR') ||
               tone.cornerRadius !== (radius > 0 ? badgeMin / 2 : 0)) {
      // A rounded shape is a pill (half the height); a square one has 0 and no cut polygon.
      return false;
    }
    if (!bound(shape, bg, 'fills')) return false;
    if (outlined) {
      return bound(shape, edge, 'strokes') && shape.strokeWeight === borderWidth && shape.strokeAlign === 'INSIDE';
    }
    return shape.strokes.length === 0;
  };
  if (tones.length !== 4 || !tones.every(ok)) {
    errors.push(`${system}: Badge width, height, padding, shape, fill, label ink or outline differ from gpui`);
  }
}
return errors;
