// Icon default size and ink (icons.rs:49–105,130–139). Glyph paths are not checked.
// Heading / Text / Label and Mono / Muted remain covered by the older text-tag checker;
// it encodes legacy examples and is not a full gpui typography correctness check.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a, b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a - b) < 0.05;
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const ink = vars.find(v => v.variableCollectionId === col?.id && v.name === 'color/text');
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const root = page?.children.find(n => n.name === 'Icon' && n.type === 'FRAME');
  const paints = n => [...(n.fills || []), ...(n.strokes || []), ...(n.children || []).flatMap(paints)];
  const good = root && root.layoutMode === 'HORIZONTAL' && near(root.itemSpacing, 12) && root.children?.length === 3 && root.children.every((n, i) => {
    const p = paints(n);
    return near(n.width, 16) && near(n.height, 16) && near(n.x, i * 28) && p.length > 0 &&
      p.every(c => c.boundVariables?.color?.id === ink?.id) && Boolean(ink);
  });
  if (!good) errors.push(`${system}: Icon default size, position or ink differs`);
}
return errors;
