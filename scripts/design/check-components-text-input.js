// Components-page TextInput: empty, enabled, unfocused, single-line and unlabelled.
// Placeholder ink uses Theme::input(true); rounded/square border layout insets are inferred.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.02;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (paints,n) => Boolean(variable(n)) && paints?.length === 1 && paints[0]?.boundVariables?.color?.id === variable(n).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const matches = page?.children.filter(n => n.name === 'TextInput' && n.type === 'FRAME') || [];
  const node = matches[0], w = 200, h = val('shape/control-height'), bw = val('shape/border-width');
  const parts = ['tl','tr','br','bl'].map(q => String(val(`shape/input-corner-${q}`)).split(':'));
  const valid = parts.every(([kind,size]) => ['square','round','cut'].includes(kind) && (kind === 'square' || Number.isFinite(Number(size))));
  const cuts = parts.map(([kind,size]) => kind === 'cut' ? Math.min(Number(size), Math.min(w,h)/3) : 0);
  const cut = cuts.some(x => x > 0);
  const shape = cut ? node?.children?.find(n => n.type === 'VECTOR') : node;
  let shapeOk = valid && near(node?.width,w) && near(node?.height,h);
  if (cut) {
    const [tl,tr,br,bl] = cuts, expected = [tl,0,w-tr,0,w,tr,w,h-br,w-br,h,bl,h,0,h-bl,0,tl];
    const got = (shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?(?:e[+-]?\d+)?/gi)?.map(Number) || [];
    shapeOk &&= node?.fills?.length === 0 && near(shape?.width,w) && near(shape?.height,h) &&
      got.length === expected.length && expected.every((v,i) => near(v,got[i]));
  } else {
    const radius = Math.min(h/2,Math.max(0,...parts.filter(([kind])=>kind==='round').map(([,size])=>Number(size))));
    shapeOk &&= !node?.children?.some(n=>n.type==='VECTOR') && near(node?.cornerRadius,radius);
  }
  shapeOk &&= bound(shape?.fills,'kit/select-bg') && bound(shape?.strokes,'kit/select-border') &&
    near(shape?.strokeWeight,bw) && shape?.strokeAlign === 'INSIDE';
  const labels = node?.children?.filter(n=>n.type==='TEXT') || [], label = labels[0], size = val('font/size/md');
  const labelOk = labels.length === 1 && node.children.length === (cut ? 2 : 1) && label?.name === 'Placeholder' &&
    label.characters === 'Placeholder' && bound(label.fills,'kit/input-placeholder') && label.layoutPositioning === 'ABSOLUTE' && near(label.fontSize,size) &&
    label.lineHeight?.unit === 'PIXELS' && near(label.lineHeight?.value,Math.round(size*1.45)) &&
    near(label.x,val('space/sm')+(cut ? 0 : bw)) && near(label.y,(h-label.height)/2);
  if (matches.length !== 1 || !shapeOk || !labelOk) errors.push(`${system}: Components TextInput geometry or exported paint differs`);
}
return errors;
