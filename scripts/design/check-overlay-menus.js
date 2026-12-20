// Open idle DropdownMenu and ContextMenu panels; trigger and overlay placement are not checked.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const near = (a,b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a-b) < 0.05;
  const bound = (n,k,name) => !!variable(name) && n?.[k]?.length === 1 && n[k][0]?.boundVariables?.color?.id === variable(name).id;
  const outline = Object.values(variable('kit/popup-border')?.valuesByMode || {}).some(v=>v.a>0);
  const page = figma.root.children.find(p=>p.name===`${system} / Components`);
  const root = name => page?.children.find(n=>n.name===name && n.type==='FRAME');
  const parts=['tl','tr','br','bl'].map(q=>String(value(`shape/menu-corner-${q}`)).split(':'));
  const xs=value('space/xs'), sm=value('space/sm'), md=value('space/md'), bw=value('shape/border-width');
  const tonal=!!value('look/tonal'), minimum=value('size/menu-row-min-height');
  const slotWidth=(value('size/icon-sm')+xs/2)*0.7;
  const pad=xs+2+(outline && !parts.some(([kind,n])=>kind==='cut' && Number(n)>0)?bw:0);
  const panelOK=(panel,labels,w=200)=>{
    if (!panel || parts.some(([kind])=>!['cut','round','square'].includes(kind))) return false;
    const rows=panel.children.filter(n=>n.type==='FRAME');
    const rowHeight=Math.max(minimum, Math.max(1, ...(rows[0]?.children || []).map(n=>n.height)) + xs);
    const h=2*pad+labels.length*rowHeight+(labels.length-1)*xs/2;
    const cuts=parts.map(([kind,size])=>kind==='cut'?Math.min(Number(size),Math.min(w,h)/3):0);
    const radius=Math.min(h/2,Math.max(0,...parts.filter(([kind])=>kind==='round').map(([,size])=>Number(size))));
    let shape=panel;
    if(cuts.some(n=>n>0)) {
      shape=panel.children.find(n=>n.type==='VECTOR');
      const [tl,tr,br,bl]=cuts, expected=[tl,0,w-tr,0,w,tr,w,h-br,w-br,h,bl,h,0,h-bl,0,tl];
      const actual=(shape?.vectorPaths?.[0]?.data||'').match(/-?\d+(?:\.\d+)?/g)?.map(Number)||[];
      if(!shape || panel.fills.length || panel.strokes.length || !near(shape.width,w) || !near(shape.height,h) || actual.length!==expected.length || !expected.every((v,i)=>near(v,actual[i]))) return false;
    } else if(panel.children.some(n=>n.type==='VECTOR') || !near(panel.cornerRadius,radius)) return false;
    if(!bound(shape,'fills','kit/popup-bg') || (outline ? !bound(shape,'strokes','kit/popup-border') || !near(shape.strokeWeight,bw) || shape.strokeAlign!=='INSIDE' : shape.strokes?.length!==0)) return false;
    if(panel.layoutMode!=='VERTICAL' || panel.layoutSizingHorizontal!=='FIXED' || panel.layoutSizingVertical!=='HUG' || !near(panel.width,w) || !near(panel.height,h) || !near(panel.itemSpacing,xs/2) || !['paddingLeft','paddingRight','paddingTop','paddingBottom'].every(k=>near(panel[k],pad)) || rows.length!==labels.length) return false;
    return rows.every((row,i)=>{
      const [slot,label]=row.children || [];
      return row.layoutMode==='HORIZONTAL' && row.children.length===2 && near(row.x,pad) && near(row.y,pad+i*(rowHeight+xs/2)) && near(row.width,w-2*pad) && near(row.height,Math.max(minimum,Math.max(1,...row.children.map(n=>n.height))+xs)) && near(row.paddingLeft,md) && near(row.paddingRight,md) && near(row.paddingTop,xs/2) && near(row.paddingBottom,xs/2) && near(row.itemSpacing,sm) && slot?.name==='Check slot' && near(slot.width,slotWidth) && near(slot.x,md) && label?.type==='TEXT' && label.characters===labels[i] && label.layoutSizingHorizontal==='FILL' && near(label.x,md+slotWidth+sm) && near(label.fontSize,tonal?14:value('font/size/md')) && bound(label,'fills','color/text') && label.textCase===(value('font/label-case')==='uppercase'?'UPPER':'ORIGINAL');
    });
  };
  const dropdown=root('DropdownMenu'), panel=dropdown?.children.find(n=>n.name==='Open menu panel');
  if(!panelOK(panel,['Edit','Share'])) errors.push(`${system}: DropdownMenu open panel geometry or paint differs`);
  if(!panelOK(root('ContextMenu'),['Open','Rename','Delete'])) errors.push(`${system}: ContextMenu open panel geometry or paint differs`);
  if(!panelOK(root('Menu submenu panel preview'),['First','Second'],176)) errors.push(`${system}: submenu panel geometry or paint differs`);
}
return errors;
