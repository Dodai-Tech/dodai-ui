// Executed inside OpenPencil after the build, and against mock nodes in the script tests.
// This checks the single default Kbd fixture, not font rendering or interaction.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find((c) => c.name.toLowerCase() === system.toLowerCase());
  const variable = (name) => vars.find((v) => v.variableCollectionId === collection?.id && v.name === name);
  const value = (name) => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find((p) => p.name === `${system} / Components`);
  const kbd = page?.children.find((n) => n.name === 'Kbd' && n.type === 'FRAME');
  const label = kbd?.children.find((n) => n.type === 'TEXT');
  // Cut shapes have their fill and stroke on an absolute vector instead of the frame.
  const shape = kbd?.children.find((n) => n.type === 'VECTOR') || kbd;
  const bound = (paints, name) => {
    const ref = variable(name);
    return ref && paints?.[0]?.boundVariables?.color?.id === ref.id;
  };
  const radius = Math.min(value('shape/radius'), (value('size/chip-height') - 2) / 4);
  const cut = value('shape/chamfer') > 0 && String(value('shape/chamfered-corners')).includes('1');
  const valid = kbd && label && label.characters === '⌘ K' &&
    Boolean(shape !== kbd) === cut &&
    kbd.height === value('size/chip-height') && kbd.paddingLeft === value('size/chip-pad') &&
    kbd.paddingRight === value('size/chip-pad') && label.fontSize === value('font/size/xs') &&
    shape.strokeWeight === value('shape/border-width') &&
    (cut || kbd.cornerRadius === radius) &&
    bound(shape.fills, 'color/surface-raised') && bound(shape.strokes, 'color/border-strong') &&
    bound(label.fills, 'color/text-muted');
  if (!valid) errors.push(`${system}: Kbd geometry, colours or label do not match the tokens`);
}
return errors;
