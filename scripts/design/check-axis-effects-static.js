// AxisGizmo at explicit yaw=0, pitch=0. Effects fixtures are not checked.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.1;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const bound = (paints,n) => paints?.length === 1 && paints[0]?.boundVariables?.color?.id === variable(n)?.id && !!variable(n);
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const root = page?.children.find(n => n.name === 'AxisGizmo' && n.type === 'FRAME');
  const find = name => root?.children?.find(n => n.name === name);
  const rect = (n,x,y,w,h) => n && near(n.x,x) && near(n.y,y) && near(n.width,w) && near(n.height,h);
  const c=65, reach=37.7, stem=3.9, hd=29.9, hc=65-65*Math.SQRT1_2;
  const disc=find('Gizmo disc'), home=find('Gizmo home'), icon=find('Gizmo home icon');
  const border=Math.max(variable('shape/border-width')?.valuesByMode[col?.defaultModeId],1);
  let ok = root && near(root.width,130) && near(root.height,130) && root.clipsContent === false &&
    rect(disc,0,0,130,130) && disc.type === 'ELLIPSE' && bound(disc.fills,'color/surface') &&
    bound(disc.strokes,'color/border-strong') && near(disc.strokeWeight,border) &&
    rect(home,hc-hd/2,hc-hd/2,hd,hd) && home.type === 'ELLIPSE' && bound(home.fills,'color/surface-raised') &&
    bound(home.strokes,'color/border') && near(home.strokeWeight,border) && icon &&
    near(icon.width,hd*.55) && near(icon.height,hd*.55) && near(icon.x,hc-icon.width/2) && near(icon.y,hc-icon.height/2);
  for (const [name,x,y,w,h,paint] of [
    ['+X',c,c-stem/2,reach,stem,'color/danger'], ['+Z',c-stem/2,c-reach,stem,reach,'color/primary'],
    ['-X',c-reach,c-stem/2,reach,stem,'color/danger']]) {
    const n=find('Gizmo stem '+name); ok = ok && rect(n,x,y,w,h) && bound(n.fills,paint);
  }
  for (const [name,x,y,d,paint,positive] of [
    ['+Y',c,c,26,'color/success',true],['+X',c+reach,c,26,'color/danger',true],
    ['+Z',c,c-reach,26,'color/primary',true],['-X',c-reach,c,18.2,'color/danger',false],
    ['-Y',c,c,18.2,'color/success',false]]) {
    const n=find('Gizmo axis '+name), label=find('Gizmo label '+name);
    ok = ok && rect(n,x-d/2,y-d/2,d,d) && n.type === 'ELLIPSE' &&
      (positive ? bound(n.fills,paint) : n.fills?.length === 0 && bound(n.strokes,paint) && near(n.strokeWeight,Math.max(d*.17,2)));
    if (positive) ok = ok && label?.type === 'TEXT' && label.characters === name[1] && near(label.fontSize,d*.55) &&
      near(label.x,x-label.width/2) && near(label.y,y-label.height/2);
  }
  const order = root?.children?.filter(n=>n.name.startsWith('Gizmo axis ')).map(n=>n.name).join('|');
  if (!ok || order !== ['+Y','+X','+Z','-X','-Y'].map(n=>'Gizmo axis '+n).join('|')) errors.push(`${system}: AxisGizmo fixed-camera geometry or bindings differ`);
}
return errors;
