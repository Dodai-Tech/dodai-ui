// Executed inside OpenPencil and against mock nodes in script tests.
// Controls Slider shows two example fractions, 0.25 and 0.6875, not control states.
// gpui controls/slider.rs::build and rail_el use 4px track/20px thumb for tonal themes,
// 6px track/size/slider-thumb otherwise, a base height thumb+4, and x=(width-thumb)*fraction,
// y=2 for the thumb. bars.rs::bar uses Theme::progress(None) for track/fill/border,
// round_shape for both rails, and progress-segments separators. Its border may affect child
// layout; our fill and separator coordinates are nominal and have not been compared by rendering.
// The non-tonal thumb colours/border come from unexported Theme::toggle, not color/primary:
// the primary binding below is only a fixture placeholder, not a gpui parity assertion.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find((c) => c.name.toLowerCase() === system.toLowerCase());
  const variable = (name) => vars.find((v) => v.variableCollectionId === collection?.id && v.name === name);
  const value = (name) => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find((p) => p.name === `${system} / Controls`);
  const states = page?.children.find((n) => n.type === 'COMPONENT_SET' && n.name === 'Slider')?.children || [];
  const near = (a, b) => typeof a === 'number' && typeof b === 'number' && Math.abs(a - b) < 0.02;
  const bound = (paints, name) => {
    const ref = variable(name);
    return Boolean(ref) && paints?.[0]?.boundVariables?.color?.id === ref.id;
  };
  const tonal = value('look/tonal') === true;
  const thumb = tonal ? 20 : value('size/slider-thumb');
  const th = tonal ? 4 : 6;
  const border = value('shape/border-width');
  const segments = value('look/progress-segments');
  const chamfer = value('shape/chamfer');
  const bits = String(value('shape/chamfered-corners'));
  const radius = value('shape/radius');
  const painted = (frame, w, h, fill, edge) => {
    if (!frame || !near(frame.width, w) || !near(frame.height, h)) return false;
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
  const ok = (state, name, fraction) => {
    if (!state || state.name !== name || !near(state.width, 160) || !near(state.height, thumb + 4)) return false;
    const track = state.children.find((n) => n.type === 'FRAME' && n.name === 'Track');
    const fill = state.children.find((n) => n.type === 'FRAME' && n.name === 'Fill');
    const knob = state.children.find((n) => n.type === 'FRAME' && n.name === 'Thumb');
    if (!painted(track, 160, th, 'kit/progress-track', 'kit/progress-border') ||
        !painted(fill, 160 * fraction, th, 'kit/progress-fill', null) ||
        !painted(knob, thumb, thumb, 'color/primary', null) ||
        !near(track.x, 0) || !near(fill.x, 0) ||
        !near(track.y, (thumb + 4 - th) / 2) || !near(fill.y, track.y) ||
        !near(knob.x, (160 - thumb) * fraction) || !near(knob.y, 2)) return false;
    const gaps = state.children.filter((n) => n.type === 'RECTANGLE' && n.name.startsWith('Segment '));
    const order = [track, fill, ...gaps, knob].map((n) => state.children.indexOf(n));
    return order.every((n, i) => n >= 0 && (i === 0 || n > order[i - 1])) &&
      Number.isInteger(segments) && segments >= 0 && gaps.length === Math.max(0, segments - 1) &&
      gaps.every((gap, i) => gap.name === `Segment ${i + 1}` && near(gap.width, 3) && near(gap.height, th) &&
        near(gap.x, 160 * (i + 1) / segments) && near(gap.y, track.y) && bound(gap.fills, 'kit/progress-track'));
  };
  const off = states.find((n) => n.name === 'State=off');
  const on = states.find((n) => n.name === 'State=on');
  if (states.length !== 2 || !ok(off, 'State=off', 0.25) || !ok(on, 'State=on', 110 / 160)) {
    errors.push(`${system}: Slider rail, thumb, fraction, separators or progress bindings differ from fixture recipe`);
  }
}
return errors;
