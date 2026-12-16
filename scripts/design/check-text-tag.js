// Executed inside OpenPencil after the build and against mocks in script tests.
// This checks fixture structure, not font rendering, contrast resolution or visual parity.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find((c) => c.name.toLowerCase() === system.toLowerCase());
  const variable = (name) => vars.find((v) => v.variableCollectionId === collection?.id && v.name === name);
  const value = (name) => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find((p) => p.name === `${system} / Components`);
  const frame = (name) => page?.children.find((n) => n.type === 'FRAME' && n.name === name);
  const normal = (node, content, size, color, upper = false) => {
    const ref = variable(color);
    const expectedCase = upper && value('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL';
    return node?.type === 'TEXT' && node.characters === content && node.fontSize === value(size) &&
      node.textCase === expectedCase && node.lineHeight?.unit === 'PERCENT' &&
      Math.abs(node.lineHeight.value - (1 + Math.sqrt(5)) * 50) < 0.001 && ref &&
      node.fills?.[0]?.boundVariables?.color?.id === ref.id;
  };
  const heading = frame('Heading / Text / Label');
  const mono = frame('Mono / Muted');
  const h = heading?.children || [];
  const m = mono?.children || [];
  if (heading?.itemSpacing !== 0 || h.length !== 4 ||
      !normal(h[0], 'Heading', 'font/size/xxl', 'color/text', true) ||
      !normal(h[1], 'Body text', 'font/size/sm', 'color/text', true) ||
      !normal(h[2], 'Label', 'font/size/sm', 'color/text-muted') ||
      !normal(h[3], 'Mono 0x2A', 'font/size/sm', 'color/text') ||
      mono?.itemSpacing !== 0 || m.length !== 2 ||
      !normal(m[0], 'fn main()', 'font/size/sm', 'color/text') ||
      !normal(m[1], 'muted caption', 'font/size/sm', 'color/text-muted')) {
    errors.push(`${system}: text fixture content, metrics or colour differ`);
  }
  const tags = frame('Tag')?.children || [];
  const tones = ['info', 'success', 'warning', 'danger'];
  const labels = ['Info', 'Done', 'Wait', 'Error'];
  const cut = ['tl', 'tr', 'br', 'bl'].some((q) => /^(cut|scoop):/.test(value(`shape/tag-corner-${q}`) || ''));
  if (tags.length !== 4 || !tags.every((tag, i) => {
    const shape = tag.children.find((n) => n.type === 'VECTOR') || tag;
    const label = tag.children.find((n) => n.type === 'TEXT');
    const fill = variable(`color/${tones[i]}`);
    return tag.type === 'FRAME' && tag.paddingLeft === value('space/sm') &&
      tag.paddingRight === value('space/sm') && tag.paddingTop === value('space/xs') / 2 &&
      tag.paddingBottom === value('space/xs') / 2 && Boolean(shape !== tag) === cut &&
      fill && shape.fills?.[0]?.boundVariables?.color?.id === fill.id &&
      label?.characters === labels[i] && label.fontSize === value('font/size/xs') &&
      label.textCase === (value('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL') &&
      label.lineHeight?.unit === 'PERCENT' && Math.abs(label.lineHeight.value - (1 + Math.sqrt(5)) * 50) < 0.001;
  })) errors.push(`${system}: solid tag fixture shape, padding, fill or label differ`);
}
return errors;
