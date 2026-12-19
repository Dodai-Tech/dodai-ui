// Fresh stopped Stopwatch and Timer geometry subsets; control and tone paints are schematic.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a, b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a - b) < 0.05;
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (paints, n) => Boolean(variable(n)) && paints?.length === 1 && paints[0]?.boundVariables?.color?.id === variable(n).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const get = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const text = (n, name, content, size) => n?.name === name && n.type === 'TEXT' && n.characters === content && near(n.fontSize, size) && bound(n.fills, 'color/text');
  const controls = (n, prefix, labels) => n?.name === `${prefix} controls` && n.layoutMode === 'HORIZONTAL' && near(n.itemSpacing, val('space/sm')) && n.children.length === labels.length && n.children.every((b, i) => b.name === `${prefix} control` && near(b.height, val('shape/control-height')) && b.children.length === 1 && b.children[0].characters === labels[i]);
  const sw = get('Stopwatch');
  if (!sw || sw.layoutMode !== 'VERTICAL' || !near(sw.itemSpacing, val('space/md')) || sw.fills?.length !== 0 || sw.children.length !== 2 || !text(sw.children[0], 'Stopwatch readout', '00:00.00', val('font/size/xxl') * 1.4) || !controls(sw.children[1], 'Stopwatch', ['Start', 'Lap', 'Reset'])) errors.push(`${system}: Stopwatch stopped readout or layout differs`);
  const timer = get('Timer'), dial = timer?.children[0], arc = dial?.children[0], label = dial?.children[1];
  if (!timer || timer.layoutMode !== 'VERTICAL' || !near(timer.itemSpacing, val('space/md')) || timer.fills?.length !== 0 || timer.children.length !== 2 || dial?.name !== 'Timer dial' || dial.layoutMode !== 'NONE' || !near(dial.width, 160) || !near(dial.height, 160) || dial.children.length !== 2 || arc?.name !== 'Timer ring' || arc.type !== 'ELLIPSE' || !near(arc.width, 160) || !near(arc.height, 160) || !near(arc.x, 0) || !near(arc.y, 0) || !near(arc.strokeWeight, 7) || !text(label, 'Timer readout', '01:00', 32) || !near(label.x, (160 - label.width) / 2) || !near(label.y, (160 - label.height) / 2) || !controls(timer.children[1], 'Timer', ['−1 min', 'Start', 'Reset', '+1 min'])) errors.push(`${system}: Timer stopped readout or layout differs`);
}
return errors;
