// Label-only explicit top tabs and example ThemeSwitcherBar: static geometry, not visual parity.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a, b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a - b) < 0.05;
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const v = name => vars.find(x => x.variableCollectionId === col?.id && x.name === name);
  const val = name => v(name)?.valuesByMode[col?.defaultModeId];
  const bound = (n, name) => !!v(name) && n?.fills?.length === 1 && n.fills[0]?.boundVariables?.color?.id === v(name).id;
  const page = figma.root.children.find(x => x.name === `${system} / Components`);
  const get = name => page?.children.find(x => x.name === name && x.type === 'FRAME');
  const segmented = val('look/segmented-tabs') === true, tonal = val('look/tonal') === true;
  const h = val('shape/control-height') - (segmented ? 6 : 0), md = val('space/md'), xs = val('space/xs');
  for (const [name, labels] of [['TabItem', ['Home']], ['Tabs', ['One', 'Two', 'Three']]]) {
    const root = get(name), row = segmented ? root?.children?.find(x => x.name === 'Tab row') : root;
    const capsule = !segmented || (root?.layoutMode === 'HORIZONTAL' && near(root.paddingLeft, val('space/xs') / 2) && near(root.paddingRight, val('space/xs') / 2) && near(root.paddingTop, val('space/xs') / 2) && near(root.paddingBottom, val('space/xs') / 2));
    const ok = capsule && row?.layoutMode === 'HORIZONTAL' && near(row.itemSpacing, xs) && row.children.length === labels.length && labels.every((s, i) => {
      const slot = row.children[i], label = slot?.children?.[0];
      return slot?.name === 'Tab slot' && slot.layoutMode === 'HORIZONTAL' && near(slot.width, 120) && near(slot.height, h) && near(slot.paddingLeft, md) && near(slot.paddingRight, md) && near(slot.x, i * (120 + xs)) && slot.children.length === 1 && label?.name === 'Tab label' && label.characters === s && near(label.fontSize, tonal ? 14 : val('font/size/md')) && label.textCase === (val('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL') && (!tonal || (label.lineHeight?.unit === 'PIXELS' && near(label.lineHeight?.value, 20)));
    });
    if (!ok) errors.push(`${system}: ${name} static tab layout differs`);
  }
  const bar = get('ThemeSwitcherBar');
  const ok = bar?.layoutMode === 'HORIZONTAL' && near(bar.itemSpacing, val('space/sm')) && bar.children.length === 3 && ['Theme A','Theme B','Theme C'].every((s,i) => {
    const button = bar.children[i], label = button?.children?.[0], variant = i === 0 ? 'primary' : 'outline';
    return button?.name === 'Theme button' && near(button.height, val('shape/control-height')) && bound(button, `button/${variant}-idle-bg`) && button.children.length === 1 && label?.name === 'Theme label' && label.characters === s && near(label.fontSize, val('font/size/md')) && label.textCase === (val('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL') && bound(label, `button/${variant}-idle-fg`) && (i === 0 || near(button.x, bar.children[i-1].x + bar.children[i-1].width + val('space/sm')));
  });
  if (!ok) errors.push(`${system}: ThemeSwitcherBar static layout or paint differs`);
}
return errors;
