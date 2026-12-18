// Card::build: fixed example width, content-hugging height; the flat theme Shape, not a role or pill.
// Only the exported Theme::card fill/border and supporting text are checked. Panel title ink is
// not exported; surface effects, glow, elevation and shadows are not modelled or checked.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find(p => p.name === `${system} / Feedback`);
  const cards = page?.children.find(n => n.name === 'Card' && n.type === 'COMPONENT_SET')?.children || [];
  const near = (a, b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a - b) < 0.02;
  const bound = (node, field, name) => Boolean(variable(name)) && node?.[field]?.length === 1 && node[field][0]?.boundVariables?.color?.id === variable(name).id;
  const ok = (c, variant) => {
    if (!c || !near(c.width, 160) || c.layoutMode !== 'VERTICAL' || c.layoutSizingVertical !== 'HUG' ||
        c.layoutSizingHorizontal !== 'FIXED' || !near(c.itemSpacing, value('space/sm')) ||
        !['paddingLeft', 'paddingRight', 'paddingTop', 'paddingBottom'].every(k => near(c[k], value('space/lg')))) return false;
    const chamfer = value('shape/chamfer'), bits = String(value('shape/chamfered-corners'));
    const cut = Math.min(chamfer, Math.min(c.width, c.height) / 3);
    const cuts = [0, 1, 2, 3].map(i => bits[i] === '1' ? cut : 0);
    let shape = c;
    if (cuts.some(x => x > 0)) {
      const [tl, tr, br, bl] = cuts, w = c.width, h = c.height;
      const coords = [tl, 0, w-tr, 0, w, tr, w, h-br, w-br, h, bl, h, 0, h-bl, 0, tl];
      shape = c.children.find(n => n.type === 'VECTOR');
      const got = (shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || c.fills.length || !near(shape.width, w) || !near(shape.height, h) || got.length !== coords.length || !coords.every((x, i) => near(got[i], x))) return false;
    } else if (c.children.some(n => n.type === 'VECTOR') || !near(c.cornerRadius, value('shape/radius'))) return false;
    const token = `kit/card-${variant.toLowerCase()}`;
    const edge = variable(`${token}-border`);
    const outlined = Object.values(edge?.valuesByMode || {}).some(x => x.a > 0);
    if (!bound(shape, 'fills', `${token}-bg`) || !edge || (outlined
      ? !bound(shape, 'strokes', `${token}-border`) || !near(shape.strokeWeight, value('shape/border-width')) || shape.strokeAlign !== 'INSIDE'
      : shape.strokes?.length !== 0)) return false;
    const labels = c.children.filter(n => n.type === 'TEXT');
    return labels.length === 2 && labels[0].characters === 'Title' && labels[1].characters === 'Supporting text' &&
      near(labels[0].fontSize, value('font/size/lg')) && near(labels[1].fontSize, value('font/size/sm')) &&
      labels.every(n => n.lineHeight?.unit === 'PERCENT' && near(n.lineHeight.value, (1 + Math.sqrt(5)) * 50)) &&
      labels[0].textCase === (value('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL') &&
      bound(labels[1], 'fills', 'color/text-muted');
  };
  if (cards.length !== 3 || !['Elevated', 'Filled', 'Outlined'].every(variant => {
    const found = cards.filter(c => c.name === `Variant=${variant}`);
    return found.length === 1 && ok(found[0], variant);
  })) errors.push(`${system}: Card shape, spacing, text or exported card paint differ from gpui`);
}
return errors;
