// Label-only primary Tab fixtures. Foregrounds are resolved state paints. Only the existing
// tonal shared-underline example is represented; backgrounds, outlines and non-tonal markers
// are omitted. Presence/outline decide the marker in the baked default mode, not paint alpha.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find(p => p.name === `${system} / Controls`);
  const states = page?.children.find(n => n.name === 'Tab' && n.type === 'COMPONENT_SET')?.children || [];
  const near = (a, b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a - b) < 0.02;
  const bound = (node, name) => Boolean(variable(name)) && node?.fills?.length === 1 && node.fills[0]?.boundVariables?.color?.id === variable(name).id;
  const tonal = value('look/tonal') === true;
  const segmented = value('look/segmented-tabs') === true;
  const height = value('shape/control-height') - (segmented ? 6 : 0);
  const selectedBg = value('tab/selected-has-bg');
  const selectedIndicator = value('tab/selected-has-indicator');
  const selectedOutline = value('tab/selected-outline');
  const validPresence = [selectedBg, selectedIndicator, selectedOutline].every(x => typeof x === 'boolean');
  const marker = tonal && !selectedBg && selectedIndicator && !selectedOutline;
  const check = (node, on) => {
    if (!node || !near(node.width, 120) || !near(node.height, height) || node.layoutMode !== 'HORIZONTAL' ||
        node.counterAxisAlignItems !== 'CENTER' || !near(node.paddingLeft, value('space/md')) ||
        !near(node.paddingRight, value('space/md')) || !near(node.paddingTop, 0) || !near(node.paddingBottom, 0)) return false;
    const labels = node.children.filter(n => n.name === 'Label' && n.type === 'TEXT');
    const indicators = node.children.filter(n => n.name === 'Indicator');
    const label = labels[0];
    if (labels.length !== 1 || label.characters !== 'Tab' ||
        !near(label.fontSize, tonal ? 14 : value('font/size/md')) ||
        label.textCase !== (value('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL') ||
        !bound(label, `tab/${on ? 'selected' : 'idle'}-fg`)) return false;
    if (tonal && (!near(label.lineHeight?.value, 20) || label.lineHeight?.unit !== 'PIXELS')) return false;
    if (!(marker && on)) return indicators.length === 0 && node.children.length === 1;
    const band = indicators[0], thickness = Math.max(3, value('shape/border-width'));
    return indicators.length === 1 && node.children.length === 2 && band.type === 'RECTANGLE' &&
      band.layoutPositioning === 'ABSOLUTE' && near(band.width, 120) && near(band.height, thickness) &&
      near(band.x, 0) && near(band.y, height - thickness) && near(band.topLeftRadius, thickness) &&
      near(band.topRightRadius, thickness) && near(band.bottomLeftRadius, 0) && near(band.bottomRightRadius, 0) &&
      bound(band, 'tab/selected-indicator');
  };
  if (!validPresence || states.length !== 2 || !['off', 'on'].every(name => {
    const found = states.filter(s => s.name === `State=${name}`);
    return found.length === 1 && check(found[0], name === 'on');
  })) errors.push(`${system}: Tab geometry, state ink or tonal marker differ from the documented fixture`);
}
return errors;
