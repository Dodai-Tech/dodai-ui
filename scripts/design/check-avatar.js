// Executed inside OpenPencil after the build, and against mock nodes in the script tests.
// gpui's Avatar (dodai-gpui data.rs, `Avatar::build`, not solid, the brand tone):
// - tile: 36 px (`Avatar::new` default), `round_shape(&t.shape, size)`: a circle on rounded designs, square
//   on flat ones, a cut corner of min(chamfer, size / 3) on Cyberpunk's chamfered corner. Fill
//   `palette.primary` at alpha 0.2 (`with_alpha(0.2)`), outline `palette.primary` at `shape/border-width`
//   inside. Initials in `palette.primary`, `size × 0.38`, uppercased (`to_uppercase`, not `format_label`).
// - status dot (`status = Some(Success)`): `round_shape(size/status-dot)`, filled `palette.success`, outlined
//   `palette.surface` at `shape/border-width`, placed `right(-space/xs/2)` and `bottom(-space/xs/2)`, so it
//   hangs half a `spacing.xs` outside the tile. The tile does not clip it.
// Checked against the flat shape rule (`Clip::outline`). This does not check the scanline texture gpui draws
// over filled tiles (`effects.scanlines`), the solid and tone variants (not in the fixture), the initials'
// font (the display family, not the theme's font), or the `Kit::Avatar` export (a different, series-solid
// recipe that other toolkits use).
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find((c) => c.name.toLowerCase() === system.toLowerCase());
  const variable = (name) => vars.find((v) => v.variableCollectionId === collection?.id && v.name === name);
  const value = (name) => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find((p) => p.name === `${system} / Feedback`);
  const avatars = page?.children.find((n) => n.name === 'Avatar')?.children || [];
  const near = (a, b) => typeof a === 'number' && Math.abs(a - b) < 0.01;
  const bound = (node, ref, paints) => Boolean(ref) && node[paints]?.[0]?.boundVariables?.color?.id === ref.id;
  const opacityOf = (node, paints) => node[paints]?.[0]?.opacity ?? 1;
  // gpui's flat shape of a `w`×`h` box: cut sizes clockwise from top-left (0 = square) and the radius.
  const shapeOf = (w, h) => {
    const chamfer = value('shape/chamfer');
    const corners = String(value('shape/chamfered-corners'));
    if (chamfer > 0 && corners.includes('1')) {
      const cut = Math.min(chamfer, Math.min(w, h) / 3);
      return { cuts: [0, 1, 2, 3].map((i) => (corners[i] === '1' ? cut : 0)), radius: 0 };
    }
    return { cuts: [0, 0, 0, 0], radius: value('shape/radius') > 0 ? h / 2 : 0 };
  };
  // A shape node (the frame, or the vector of a cut shape) with its fill and outline bound as gpui paints them.
  const painted = (frame, w, h, fillName, strokeName, opacity) => {
    const want = shapeOf(w, h);
    const fill = variable(fillName);
    const stroke = variable(strokeName);
    let shape = frame;
    if (want.cuts.some((cut) => cut > 0)) {
      const [tl, tr, br, bl] = want.cuts;
      const coords = [tl, 0, w - tr, 0, w, tr, w, h - br, w - br, h, bl, h, 0, h - bl, 0, tl];
      shape = frame.children.find((n) => n.type === 'VECTOR');
      const got = (shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || frame.cornerRadius !== 0 || frame.fills.length !== 0 || !near(shape.width, w) ||
          !near(shape.height, h) || got.length !== coords.length || !coords.every((x, i) => near(got[i], x))) return false;
    } else if (frame.children.some((n) => n.type === 'VECTOR') || !near(frame.cornerRadius, want.radius)) {
      return false;
    }
    return bound(shape, fill, 'fills') && near(opacityOf(shape, 'fills'), opacity) &&
      bound(shape, stroke, 'strokes') && near(shape.strokeWeight, value('shape/border-width')) &&
      shape.strokeAlign === 'INSIDE';
  };
  const ok = (avatar) => {
    const d = 36;
    const initials = avatar.children.find((n) => n.type === 'TEXT');
    const dot = avatar.children.find((n) => n.name === 'Status' && n.type === 'FRAME');
    const isOn = avatar.name === 'Status=on';
    const base = avatar.width === d && avatar.height === d && avatar.clipsContent === false &&
      painted(avatar, d, d, 'color/primary', 'color/primary', 0.2) &&
      Boolean(initials) && initials.characters === 'AB' && near(initials.fontSize, d * 0.38) &&
      bound(initials, variable('color/primary'), 'fills');
    if (!base) return false;
    if (!isOn) return !dot;
    const s = value('size/status-dot');
    return Boolean(dot) && near(dot.width, s) && near(dot.height, s) &&
      near(dot.x, d - s + value('space/xs') / 2) && near(dot.y, d - s + value('space/xs') / 2) &&
      painted(dot, s, s, 'color/success', 'color/surface', 1);
  };
  if (avatars.length !== 2 || !avatars.every(ok)) {
    errors.push(`${system}: Avatar tile shape, fill, outline, initials or status dot differ from gpui`);
  }
}
return errors;
