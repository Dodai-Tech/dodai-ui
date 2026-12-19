// Rating (three whole stars) and default FormField with a supplied rest-state input.
// Rating SVG is an approximation of gpui's per-state icon variants; visual fidelity is not tested.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const find = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const near = (a,b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a-b) < 0.05;
  const bound = (n, field, name) => !!variable(name) && n?.[field]?.length === 1 && n[field][0]?.boundVariables?.color?.id === variable(name).id;
  const xs = value('space/xs'), xl = value('font/size/xl'), ctrl = value('shape/control-height');
  const sm = value('font/size/sm'), fs = value('font/size/xs'), md = value('font/size/md'), bw = value('shape/border-width');
  const inkRefs = n => {
    const refs = [];
    if (!n) return refs;
    for (const key of ['fills', 'strokes']) for (const p of (Array.isArray(n[key]) ? n[key] : [])) {
      if (p.visible !== false && (p.opacity ?? 1) > 0) refs.push(p.boundVariables?.color?.id);
    }
    for (const child of n.children || []) refs.push(...inkRefs(child));
    return refs;
  };
  const rating = find('Rating'), stars = rating?.children || [];
  const ratingOK = rating?.layoutMode === 'HORIZONTAL' && near(rating.itemSpacing, xs / 2) && stars.length === 5 && stars.every((s, i) => {
    const color = variable(i < 3 ? 'color/primary' : 'color/border-strong');
    const inks = inkRefs(s);
    return s.name === 'Star' && near(s.width,xl) && near(s.height,xl) && near(s.x,i*(xl+xs/2)) && !!color && inks.length > 0 && inks.every(id => id === color.id);
  });
  const form = find('FormField'), labelRow = form?.children?.find(n => n.name === 'Label row');
  const controls = form?.children?.find(n => n.name === 'Controls'), help = form?.children?.find(n => n.name === 'Form help');
  const label = labelRow?.children?.find(n => n.name === 'Form label'), input = controls?.children?.find(n => n.name === 'Form control');
  const text = input?.children?.find(n => n.name === 'Field text');
  const parts = ['tl','tr','br','bl'].map(q => String(value(`shape/input-corner-${q}`)).split(':'));
  const valid = parts.every(([kind,n]) => ['square','round','cut'].includes(kind) && (kind === 'square' || Number.isFinite(Number(n))));
  const cuts = parts.map(([kind,n]) => kind === 'cut' ? Math.min(Number(n), Math.min(220,ctrl)/3) : 0);
  const cut = cuts.some(x => x > 0), radius = Math.min(ctrl/2, Math.max(0,...parts.filter(([kind])=>kind==='round').map(([,n])=>Number(n))));
  let target = input, shapeOK = valid && near(input?.width,220) && near(input?.height,ctrl);
  if (cut) {
    target = input?.children?.find(n=>n.type==='VECTOR');
    const [tl,tr,br,bl]=cuts, expected=[tl,0,220-tr,0,220,tr,220,ctrl-br,220-br,ctrl,bl,ctrl,0,ctrl-bl,0,tl];
    const points=(target?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
    shapeOK = shapeOK && input?.fills?.length === 0 && near(target?.width,220) && near(target?.height,ctrl) && points.length===expected.length && expected.every((v,i)=>near(v,points[i]));
  } else shapeOK = shapeOK && !input?.children?.some(n=>n.type==='VECTOR') && near(input?.cornerRadius,radius);
  shapeOK = shapeOK && bound(target,'fills','kit/select-bg') && bound(target,'strokes','kit/select-border') && near(target?.strokeWeight,bw) && target?.strokeAlign === 'INSIDE';
  const caseExpected = value('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL';
  const phi=(1+Math.sqrt(5))*50;
  const labelOK = label?.type==='TEXT' && label.characters==='Label' && near(label.fontSize,sm) && label.textCase===caseExpected && label.lineHeight?.unit==='PERCENT' && near(label.lineHeight.value,phi) && bound(label,'fills','color/text');
  const helpOK = help?.type==='TEXT' && help.characters==='Helper text' && near(help.fontSize,fs) && help.lineHeight?.unit==='PERCENT' && near(help.lineHeight.value,phi) && bound(help,'fills','color/text-muted');
  const inset = cut ? 0 : bw;
  const formOK = form?.layoutMode==='VERTICAL' && form.children?.length===3 && near(form.itemSpacing,xs) && near(labelRow?.x,0) && near(labelRow?.y,0) && labelRow?.children?.length===1 && near(labelRow.itemSpacing,xs/2) && labelOK && controls?.layoutMode==='VERTICAL' && near(controls.itemSpacing,xs) && controls.children?.length===1 && near(controls.x,0) && near(controls.y,labelRow.height+xs) && near(input?.x,0) && near(input?.y,0) && shapeOK && input?.children?.filter(n=>n.type!=='VECTOR').length===1 && text?.type==='TEXT' && text.characters==='Value' && text.layoutPositioning==='ABSOLUTE' && near(text.fontSize,md) && text.lineHeight?.unit==='PIXELS' && near(text.lineHeight.value,Math.round(md*1.45)) && bound(text,'fills','kit/select-fg') && near(text.x,value('space/sm')+inset) && near(text.y,(ctrl-text.height)/2) && helpOK && near(help.x,0) && near(help.y,controls.y+controls.height+xs);
  if (!ratingOK) errors.push(`${system}: Rating geometry or exported paints differ`);
  if (!formOK) errors.push(`${system}: FormField geometry or exported paints differ`);
}
return errors;
