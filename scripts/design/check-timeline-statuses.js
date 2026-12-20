// Explicit Success, Warning and Danger Timeline events; no optional time or detail.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.05;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const value = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (n,k,key) => !!variable(key) && n?.[k]?.length === 1 && n[k][0]?.boundVariables?.color?.id === variable(key).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const timeline = page?.children.find(n => n.name === 'Timeline / statuses' && n.type === 'FRAME');
  const rows = timeline?.children?.filter(n => n.name === 'Timeline row') || [];
  const md = value('space/md'), size = value('font/size/md'), ch = value('shape/chamfer'), bits = String(value('shape/chamfered-corners'));
  const cut = ch > 0 && bits.includes('1');
  const named = (n,name) => n?.children?.find(c => c.name === name);
  const statuses = [['Success','color/success'],['Warning','color/warning'],['Danger','color/danger']];
  const ok = timeline?.layoutMode === 'VERTICAL' && near(timeline.itemSpacing,0) && rows.length === 3 && rows.every((r,i) => {
    const [title, ink] = statuses[i], body = named(r,'Event body'), text = named(body,'Event title');
    const marker = named(r,'Event marker'), rail = named(r,'Event rail');
    let target = marker, shapeOK = near(marker?.cornerRadius,value('shape/radius') > 0 ? 6 : 0);
    if (cut) {
      target = marker?.children?.find(n => n.type === 'VECTOR');
      const c = Math.min(ch,4), [tl,tr,br,bl] = [0,1,2,3].map(j=>bits[j] === '1' ? c : 0);
      const expected = [tl,0,12-tr,0,12,tr,12,12-br,12-br,12,bl,12,0,12-bl,0,tl];
      const coords = (target?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      shapeOK = marker?.fills?.length === 0 && near(target?.x,0) && near(target?.y,0) && near(target?.width,12) && near(target?.height,12) && coords.length === expected.length && expected.every((n,j)=>near(n,coords[j]));
    }
    return near(r.x,0) && near(r.y,i ? rows[i-1].y+rows[i-1].height : 0) && near(r.itemSpacing,0) &&
      near(body?.x,0) && near(body?.y,0) && near(body?.paddingLeft,12+md) && near(body?.paddingBottom,md) && near(body?.height,text?.height+md) && near(r.height,body?.height) &&
      text?.type === 'TEXT' && text.characters === title && near(text.fontSize,size) && near(text.x,12+md) && bound(text,'fills','color/text') && text.textCase === (value('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL') && text.lineHeight?.unit === 'PERCENT' && near(text.lineHeight.value,(1+Math.sqrt(5))*50) &&
      near(marker?.x,0) && near(marker?.y,0) && near(marker?.width,12) && near(marker?.height,12) && shapeOK && bound(target,'fills',ink) && target?.strokes?.length === 0 &&
      near(rail?.x,5) && near(rail?.y,12) && near(rail?.width,2) && near(rail?.height,r.height-12) && bound(rail,'fills',i < 2 ? 'color/border-strong' : 'color/background');
  });
  if (!ok) errors.push(`${system}: Timeline status previews differ`);
}
return errors;
