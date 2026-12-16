// Executed inside OpenPencil after the build, and against mock nodes in the script tests.
// These classic comparison fixtures have a selected fill, not a tonal check or dividers.
const errors = [];
for (const system of ['Cyberpunk', 'Dodai', 'Swiss']) {
  const page = figma.root.children.find((p) => p.name === `${system} / Components`);
  const strip = page?.children.find((n) => n.name === 'Segmented' && n.type === 'FRAME');
  // Cut-corner shapes also contain vector backgrounds and scanlines.
  const parts = (strip?.children || []).filter((n) => n.type === 'FRAME');
  const valid = parts.length === 3 && parts.every((part, i) => {
    const labels = part.children.filter((n) => n.type === 'TEXT');
    const filled = part.fills.length > 0 || part.children.some((n) => n.type === 'VECTOR' && n.fills.length > 0);
    return filled === (i === 0) && !part.children.some((n) => n.type === 'FRAME') &&
      labels.length === 1 && labels[0].characters === ['Day', 'Week', 'Month'][i];
  });
  if (!valid) errors.push(`${system}: classic Segmented must have three labels and one selected fill`);
}
return errors;
