// Executed inside OpenPencil after the build, and against mock nodes in the script tests.
// gpui's Chip at rest (dodai-gpui data.rs, `chip_style` = `Theme::chip(ItemState)` with `hovered` false,
// which is `Kit::Chip{selected}`): the fill, label ink and outline are the exported
// `kit/chip-{on,off}-{bg,fg,border}`, so each design's own selected and unselected recipe applies
// (Dodai and Swiss fill the selected chip with `primary`, Neo-Brutalism and Material draw theirs with
// their own outline and ink). The outline is `shape/border-width` wide, drawn inside, and absent when no
// mode has an opaque outline. Modes are checked by identity: every binding is to the collection's
// variable, so each mode resolves its own colour. The outline test reads the value in every mode. This
// does not check the shape (pill, cut corner), the height, the width or the label size: those are open
// (see docs/DESIGN.md).
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find((c) => c.name.toLowerCase() === system.toLowerCase());
  const variable = (name) => vars.find((v) => v.variableCollectionId === collection?.id && v.name === name);
  const value = (name) => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find((p) => p.name === `${system} / Feedback`);
  const chips = page?.children.find((n) => n.name === 'Chip')?.children || [];
  const bound = (node, ref, paints) => Boolean(ref) && node[paints]?.[0]?.boundVariables?.color?.id === ref.id;
  const ok = (chip) => {
    const state = chip.name === 'Selected=true' ? 'on' : chip.name === 'Selected=false' ? 'off' : '?';
    const bg = variable(`kit/chip-${state}-bg`);
    const fg = variable(`kit/chip-${state}-fg`);
    const edge = variable(`kit/chip-${state}-border`);
    const outlined = Object.values(edge?.valuesByMode || {}).some((x) => x.a > 0);
    const label = chip.children.find((n) => n.type === 'TEXT');
    if (!bound(chip, bg, 'fills') || !label || !bound(label, fg, 'fills')) return false;
    if (outlined) {
      return bound(chip, edge, 'strokes') && chip.strokeWeight === value('shape/border-width') &&
        chip.strokeAlign === 'INSIDE';
    }
    return chip.strokes.length === 0;
  };
  if (chips.length !== 2 || !chips.every(ok)) {
    errors.push(`${system}: Chip fill, label ink or outline differ from gpui's chip at rest`);
  }
}
return errors;
