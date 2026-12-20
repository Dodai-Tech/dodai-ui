// Structural Scanlines and FrostedScene previews, not effect appearance or GPU fidelity.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a, b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a - b) < 0.05;
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const get = n => page?.children.find(x => x.name === n && x.type === 'FRAME');
  const overlay = get('Scanlines'), enabled = val('effect/scanlines');
  const lines = overlay?.children || [];
  if (!overlay || !near(overlay.width, 160) || !near(overlay.height, 80) || !overlay.clipsContent ||
      (enabled !== 'on' && enabled !== 'off') || lines.length !== (enabled === 'on' ? 27 : 0) ||
      !lines.every((line, i) => line.name === 'Scanline placeholder' && line.type === 'RECTANGLE' &&
        near(line.x, 0) && near(line.y, i * 3) && near(line.width, 160) && near(line.height, 1))) {
    errors.push(`${system}: Scanlines preview geometry or enablement differs`);
  }
  const scene = get('FrostedScene'), panel = scene?.children?.find(c => c.name === 'Scene panel');
  const content = panel?.children?.find(c => c.name === 'Scene content'), md = val('space/md');
  if (!scene || !near(scene.width, 220) || !near(scene.height, 110) || !scene.clipsContent ||
      scene.children.length !== 1 || !panel || !near(panel.x, 50) || !near(panel.y, 25) ||
      !near(panel.width, 120) || !near(panel.height, 60) || !near(panel.cornerRadius, md) ||
      panel.children.length !== 1 || !content || !near(content.x, 0) || !near(content.y, 0) ||
      !near(content.width, 120) || !near(content.height, 60) ||
      !['paddingLeft', 'paddingRight', 'paddingTop', 'paddingBottom'].every(k => near(content[k], md))) {
    errors.push(`${system}: FrostedScene panel geometry differs`);
  }
}
return errors;
