// Uncropped, primary idle text Buttons with explicit ControlSize; default-mode geometry only.
// Rounded/square border insets are inferred, not visually verified.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a-b) < 0.05;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (paints,n) => Boolean(variable(n)) && paints?.length === 1 && paints[0]?.boundVariables?.color?.id === variable(n).id;
  const outlined = Object.values(variable('button/primary-idle-border')?.valuesByMode || {}).some(v => v.a > 0);
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const matches = page?.children.filter(n => n.name === 'Button / explicit sizes' && n.type === 'FRAME') || [];
  const root = matches[0], sizes = ['xs','sm','md','lg','xl'];
  const ok = (c,size) => {
    const h = val(`size/control-${size}-height`), pad = val(`size/control-${size}-padding`), fs = val(`size/control-${size}-text-size`);
    if (!c || c.type !== 'FRAME' || c.layoutMode !== 'HORIZONTAL' || c.layoutSizingHorizontal !== 'HUG' ||
        c.layoutSizingVertical !== 'FIXED' || c.primaryAxisAlignItems !== 'CENTER' || c.counterAxisAlignItems !== 'CENTER' ||
        !near(c.height,h) || !near(c.paddingTop,0) || !near(c.paddingBottom,0)) return false;
    const w = c.width, parts = ['tl','tr','br','bl'].map(q => String(val(`shape/button-corner-${q}`)).split(':'));
    if (parts.some(([kind,n]) => !['cut','round','square'].includes(kind) || (kind !== 'square' && !Number.isFinite(Number(n))))) return false;
    const cuts = parts.map(([kind,n]) => kind === 'cut' ? Math.min(Number(n),Math.min(w,h)/3) : 0), cut = cuts.some(x => x > 0);
    const shape = cut ? c.children.find(n => n.type === 'VECTOR') : c;
    if (cut) {
      const [tl,tr,br,bl] = cuts, expected = [tl,0,w-tr,0,w,tr,w,h-br,w-br,h,bl,h,0,h-bl,0,tl];
      const got = (shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?(?:e[+-]?\d+)?/gi)?.map(Number) || [];
      if (!shape || c.fills.length || c.strokes.length || !near(shape.width,w) || !near(shape.height,h) ||
          got.length !== expected.length || !expected.every((x,i) => near(x,got[i]))) return false;
    } else {
      const radius = Math.min(h/2,Math.max(0,...parts.filter(([kind])=>kind==='round').map(([,n])=>Number(n))));
      if (c.children.some(n=>n.type==='VECTOR') || !near(c.cornerRadius,radius)) return false;
    }
    const inset = outlined && !cut ? val('shape/border-width') : 0;
    if (!bound(shape?.fills,'button/primary-idle-bg') || !bound(shape?.strokes,'button/primary-idle-border') ||
        !near(shape.strokeWeight,outlined ? val('shape/border-width') : 0) || shape.strokeAlign !== 'INSIDE' ||
        !near(c.paddingLeft,pad+inset) || !near(c.paddingRight,pad+inset)) return false;
    const labels = c.children.filter(n=>n.type==='TEXT'), label = labels[0];
    return labels.length === 1 && label.name === 'Button label' && label.characters === 'Button' &&
      bound(label.fills,'button/primary-idle-fg') && near(label.fontSize,fs) &&
      label.textCase === (val('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL') &&
      label.lineHeight?.unit === 'PERCENT' && near(label.lineHeight.value,(1+Math.sqrt(5))*50) &&
      near(label.x,c.paddingLeft) && near(label.y,(h-label.height)/2) && near(w,label.width+c.paddingLeft+c.paddingRight);
  };
  if (matches.length !== 1 || root.layoutMode !== 'VERTICAL' || root.primaryAxisAlignItems !== 'MIN' ||
      !near(root.itemSpacing,val('space/sm')) || root.children.length !== sizes.length ||
      !sizes.every((s,i) => root.children[i]?.name === `Button ${s}` && ok(root.children[i],s))) {
    errors.push(`${system}: explicit Button size metrics, shape or paint differs`);
  }
}
return errors;
