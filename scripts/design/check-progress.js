// Executed inside OpenPencil and against mock nodes in script tests. The 160px bars show
// 50/160 and 120/160, not off/on interaction states. ProgressBar::build calls m3_bar for
// tonal themes and bar otherwise; the latter uses round_shape and Theme::progress(None).
// Child bounds inside a gpui layout border are not visually verified: the non-tonal fill
// and segment coordinates below use nominal outer-track fractions.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find((c) => c.name.toLowerCase() === system.toLowerCase());
  const variable = (name) => vars.find((v) => v.variableCollectionId === collection?.id && v.name === name);
  const value = (name) => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find((p) => p.name === `${system} / Controls`);
  const states = page?.children.find((n) => n.type === 'COMPONENT_SET' && n.name === 'Progress')?.children || [];
  const near = (a, b) => typeof a === 'number' && typeof b === 'number' && Math.abs(a - b) < 0.02;
  const bound = (paints, name) => {
    const ref = variable(name);
    return Boolean(ref) && paints?.length === 1 && paints[0]?.boundVariables?.color?.id === ref.id;
  };
  const tonal = value('look/tonal') === true;
  const h = tonal ? 4 : value('size/bar-thickness');
  const chamfer = value('shape/chamfer');
  const bits = String(value('shape/chamfered-corners'));
  const radius = value('shape/radius');
  const border = value('shape/border-width');
  const segments = value('look/progress-segments');
  const painted = (frame, w, fill, edge) => {
    if (!frame || !near(frame.x, 0) || !near(frame.y, 0) || !near(frame.width, w) || !near(frame.height, h)) return false;
    const isCut = chamfer > 0 && bits.includes('1');
    let shape = frame;
    if (isCut) {
      const cut = Math.min(chamfer, Math.min(w, h) / 3);
      const [tl, tr, br, bl] = [0, 1, 2, 3].map((i) => bits[i] === '1' ? cut : 0);
      const coords = [tl, 0, w - tr, 0, w, tr, w, h - br, w - br, h, bl, h, 0, h - bl, 0, tl];
      shape = frame.children.find((n) => n.type === 'VECTOR');
      const got = (shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || frame.fills.length || !near(frame.cornerRadius, 0) ||
          !near(shape.width, w) || !near(shape.height, h) || got.length !== coords.length ||
          !coords.every((x, i) => near(got[i], x))) return false;
    } else if (frame.children.some((n) => n.type === 'VECTOR') || !near(frame.cornerRadius, radius > 0 ? h / 2 : 0)) {
      return false;
    }
    if (!bound(shape.fills, fill)) return false;
    if (!edge) return shape.strokes.length === 0;
    const edgeVar = variable(edge);
    const outlined = Object.values(edgeVar?.valuesByMode || {}).some((x) => x.a > 0);
    return outlined ? bound(shape.strokes, edge) && near(shape.strokeWeight, border) && shape.strokeAlign === 'INSIDE'
      : Boolean(edgeVar) && shape.strokes.length === 0;
  };
  const ok = (state, name, active) => {
    if (!state || state.name !== name || !near(state.width, 160) || !near(state.height, h)) return false;
    const children = state.children;
    const find = (n) => children.find((x) => x.name === n);
    if (tonal) {
      const fill = find('Fill'), track = find('Track'), stop = find('Stop');
      const rect = (n, x, w, ink) => n?.type === 'RECTANGLE' && near(n.x, x) && near(n.y, 0) &&
        near(n.width, w) && near(n.height, 4) && near(n.cornerRadius, 2) &&
        bound(n.fills, ink) && n.strokes.length === 0;
      return children.length === 3 && children[0] === fill && children[1] === track && children[2] === stop &&
        rect(fill, 0, active, 'kit/progress-fill') && rect(track, active + 4, 156 - active, 'kit/progress-track') &&
        stop?.type === 'ELLIPSE' && near(stop.x, 156) && near(stop.y, 0) && near(stop.width, 4) && near(stop.height, 4) &&
        bound(stop.fills, 'kit/progress-fill') && stop.strokes.length === 0;
    }
    const track = find('Track'), fill = find('Fill');
    const gaps = children.filter((n) => n.type === 'RECTANGLE' && n.name.startsWith('Segment '));
    return track?.type === 'FRAME' && fill?.type === 'FRAME' &&
      painted(track, 160, 'kit/progress-track', 'kit/progress-border') &&
      painted(fill, active, 'kit/progress-fill', null) && Number.isInteger(segments) && segments >= 0 &&
      children.length === 2 + Math.max(0, segments - 1) && children[0] === track && children[1] === fill &&
      gaps.length === Math.max(0, segments - 1) && gaps.every((gap, i) => children[2 + i] === gap &&
        gap.name === `Segment ${i + 1}` && near(gap.width, 3) && near(gap.height, h) &&
        near(gap.x, 160 * (i + 1) / segments) && near(gap.y, 0) &&
        bound(gap.fills, 'kit/progress-track') && gap.strokes.length === 0);
  };
  const off = states.find((n) => n.name === 'State=off');
  const on = states.find((n) => n.name === 'State=on');
  if (states.length !== 2 || !ok(off, 'State=off', 50) || !ok(on, 'State=on', 120)) {
    errors.push(`${system}: Progress geometry, shape, order or progress bindings differ from fixture recipe`);
  }
}
return errors;
