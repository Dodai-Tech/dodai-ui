// Executed inside OpenPencil after the build, and against mock nodes in the script tests.
// gpui's Switch (`Toggle`, dodai-gpui controls/choice.rs) at rest, off and on:
// - tonal designs (`look/tonal`) take the M3 switch (`M3Look::switch`): the track is `switch-track-w` ×
//   `switch-track-h`, outlined in gpui's `OUTLINE` = 2 px inside; the thumb is `switch-handle-off|on`, at
//   `(h − d)/2` from the start or `w − d − (h − d)/2` from the end, compensated for the outline.
// - the other designs take the non-M3 switch (`choice.rs`, after `if t.look().tonal`): the track is
//   `h = selection-box + 2` tall and `w = 1.9 h` wide, outlined in `shape/border-width` (`toggle_style` is
//   `from_tokens`, whose stroke is the theme's border width, not `OUTLINE`); the thumb is `d = round(h × 0.64)`,
//   at `inset = (h − d)/2 − 1` from the start, or `w − d − inset − 1` from the end, and at `inset` from the top.
//   A Rounded or Square track has its outline in the layout border, so the thumb offsets add the border width. A
//   Chamfered track (Cyberpunk) paints its outline over its content and has no layout border: no offset. The Cyberpunk
//   case is measured on a 2x gpui render (track 42 × 22, thumb 14, top 3, on-start 24); the Rounded and Square offset is
//   inferred from `shaped_base` and the M3 `OUTLINE` compensation, and has not been measured.
// - both: the track is `round_shape` of its height (`flatShape`): a pill, square on Swiss, a cut corner on
//   Cyberpunk. The thumb is `round_shape` of its size, with no outline.
// The track and thumb colours are the design's toggle recipe (`Theme::toggle`), which no export carries, so they
// are not checked. Hover, focus and disabled are on the Components page and are not checked. See docs/DESIGN.md.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find((c) => c.name.toLowerCase() === system.toLowerCase());
  const variable = (name) => vars.find((v) => v.variableCollectionId === collection?.id && v.name === name);
  const value = (name) => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find((p) => p.name === `${system} / Controls`);
  const set = page?.children.find((n) => n.name === 'Switch');
  const states = set?.children || [];
  const tonal = value('look/tonal') === true;
  const near = (a, b) => typeof a === 'number' && Math.abs(a - b) < 0.01;
  const bound = (node, ref, paints) => Boolean(ref) && node[paints]?.[0]?.boundVariables?.color?.id === ref.id;
  // The flat shape of a `w`×`h` box: cut sizes clockwise from top-left (0 = square) and the radius.
  const shapeOf = (w, h) => {
    const chamfer = value('shape/chamfer');
    const corners = String(value('shape/chamfered-corners'));
    if (chamfer > 0 && corners.includes('1')) {
      const cut = Math.min(chamfer, Math.min(w, h) / 3);
      return { cuts: [0, 1, 2, 3].map((i) => (corners[i] === '1' ? cut : 0)), radius: 0 };
    }
    return { cuts: [0, 0, 0, 0], radius: value('shape/radius') > 0 ? h / 2 : 0 };
  };
  // The painted shape of a frame: its cut polygon child, or the frame itself, with its fill bound and, when
  // given, its outline bound at `strokeWidth`, drawn inside.
  const painted = (frame, w, h, fillName, strokeName, strokeWidth) => {
    const want = shapeOf(w, h);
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
    if (!bound(shape, variable(fillName), 'fills')) return false;
    if (!strokeName) return shape.strokes.length === 0;
    return bound(shape, variable(strokeName), 'strokes') && near(shape.strokeWeight, strokeWidth) &&
      shape.strokeAlign === 'INSIDE';
  };
  // Geometry at rest for one state, from the exported tokens and gpui's constants.
  const expected = (on) => {
    const bw = value('shape/border-width');
    const h = tonal ? value('size/switch-track-h') : value('size/selection-box') + 2;
    const w = tonal ? value('size/switch-track-w') : h * 1.9;
    const outline = tonal ? 2 : bw;
    const d = tonal ? (on ? value('size/switch-handle-on') : value('size/switch-handle-off')) : Math.round(h * 0.64);
    const inset = (h - d) / 2 - 1;
    const chamfered = value('shape/chamfer') > 0 && String(value('shape/chamfered-corners')).includes('1');
    const inner = tonal || chamfered ? 0 : bw;
    const x = tonal ? (on ? w - d - (h - d) / 2 : (h - d) / 2) : (on ? w - d - inset - 1 + inner : inset + inner);
    const y = tonal ? (h - d) / 2 : inset + inner;
    return { w, h, outline, d, x, y };
  };
  const ok = (state) => {
    const on = state.name === 'State=on';
    const track = state.children.find((n) => n.name === 'Track' && n.type === 'FRAME');
    const handle = state.children.find((n) => n.name === 'Handle' && n.type === 'FRAME');
    const e = expected(on);
    return Boolean(track) && Boolean(handle) && near(track.width, e.w) && near(track.height, e.h) &&
      painted(track, e.w, e.h, on ? 'color/primary' : 'color/surface-container-highest', 'color/outline', e.outline) &&
      near(handle.width, e.d) && near(handle.height, e.d) && near(handle.x, e.x) && near(handle.y, e.y) &&
      painted(handle, e.d, e.d, on ? 'color/on-primary' : 'color/outline', null, 0);
  };
  if (states.length !== 2 || !states.every(ok)) {
    errors.push(`${system}: Switch track or thumb size, placement, shape or outline differ from gpui`);
  }
}
return errors;
