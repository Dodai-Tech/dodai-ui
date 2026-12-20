// Idle Menu and standalone row preview plus plain DodaiTooltip. Effects, dynamic modes and
// highlighted, disabled, checked or nested rows are deliberately outside this check.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const near = (a, b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a-b) < 0.02;
  const bound = (n, field, name) => !!variable(name) && n?.[field]?.length === 1 && n[field][0]?.boundVariables?.color?.id === variable(name).id;
  const opaque = name => Object.values(variable(name)?.valuesByMode || {}).some(v => v.a > 0);
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const find = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const tonal = !!value('look/tonal'), xs = value('space/xs'), sm = value('space/sm'), md = value('space/md'), bw = value('shape/border-width');
  const minimum = value('size/menu-row-min-height'), slotWidth = (value('size/icon-sm') + xs/2) * 0.7;
  const shapeOK = (frame, role, fill, border) => {
    if (!frame) return false;
    const w=frame.width, h=frame.height;
    let cuts, radius;
    if (role) {
      const parts = ['tl','tr','br','bl'].map(q => String(value(`shape/${role}-corner-${q}`)).split(':'));
      if (parts.some(([kind]) => !['cut','round','square'].includes(kind))) return false;
      cuts = parts.map(([kind, size]) => kind === 'cut' ? Math.min(Number(size), Math.min(w,h)/3) : 0);
      radius = Math.min(h/2, Math.max(0, ...parts.filter(([kind]) => kind === 'round').map(([,size]) => Number(size))));
    } else {
      const chamfer=value('shape/chamfer'), bits=String(value('shape/chamfered-corners'));
      cuts=[0,1,2,3].map(i=>bits[i]==='1' ? Math.min(chamfer,Math.min(w,h)/3) : 0);
      radius=value('shape/radius');
    }
    let shape=frame;
    if (cuts.some(x=>x>0)) {
      shape=frame.children.find(n=>n.type==='VECTOR');
      const [tl,tr,br,bl]=cuts, expected=[tl,0,w-tr,0,w,tr,w,h-br,w-br,h,bl,h,0,h-bl,0,tl];
      const actual=(shape?.vectorPaths?.[0]?.data || '').match(/-?\d+(?:\.\d+)?/g)?.map(Number) || [];
      if (!shape || frame.fills.length || !near(shape.width,w) || !near(shape.height,h) || actual.length !== expected.length || !expected.every((v,i)=>near(v,actual[i]))) return false;
    } else if (frame.children.some(n=>n.type==='VECTOR') || !near(frame.cornerRadius,radius)) return false;
    const outlined=border && opaque(border);
    return bound(shape,'fills',fill) && (outlined ? bound(shape,'strokes',border) && near(shape.strokeWeight,bw) && shape.strokeAlign==='INSIDE' : shape.strokes?.length===0);
  };
  const heightOf = row => Math.max(minimum, Math.max(1, ...((row?.children || []).map(n => n.height))) + xs);
  const rowOK = (row, title, width, shortcut) => {
    if (!row || row.layoutMode!=='HORIZONTAL' || !near(row.width,width) || !near(row.height,heightOf(row)) || row.primaryAxisAlignItems!=='MIN' ||
      !near(row.paddingLeft,md) || !near(row.paddingRight,md) || !near(row.paddingTop,xs/2) || !near(row.paddingBottom,xs/2) || !near(row.itemSpacing,sm) || row.fills.length || row.strokes.length) return false;
    const [slot,label,key] = row.children;
    if (row.children.length !== (shortcut ? 3 : 2) || slot?.name!=='Check slot' || !near(slot.width,slotWidth) || !near(slot.x,md) ||
      label?.type!=='TEXT' || label.characters!==title || label.layoutSizingHorizontal!=='FILL' || !near(label.x,md+slotWidth+sm) ||
      !near(label.fontSize,tonal ? 14 : value('font/size/md')) || !bound(label,'fills','color/text') ||
      label.textCase !== (value('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL')) return false;
    if (tonal ? label.lineHeight?.unit!=='PIXELS' || !near(label.lineHeight.value,20) : label.lineHeight?.unit!=='PERCENT' || !near(label.lineHeight.value,(1+Math.sqrt(5))*50)) return false;
    return !shortcut || key?.characters === '⌘ C' && bound(key,'fills','color/text-muted') && near(key.fontSize,value('font/size/sm')) && near(key.x,label.x+label.width+sm) && near(key.x+key.width,width-md);
  };
  const menu=find('Menu'), tip=find('Tooltip / DodaiTooltip'), item=find('MenuItem');
  const parts=['tl','tr','br','bl'].map(q=>String(value(`shape/menu-corner-${q}`)).split(':'));
  const cut=parts.some(([kind,size])=>kind==='cut' && Number(size)>0);
  const pad=xs+2+(opaque('kit/popup-border') && !cut ? bw : 0);
  const rows=menu?.children?.filter(n=>n.type==='FRAME') || [];
  const height = heightOf(rows[0]);
  const menuOK=menu?.layoutMode==='VERTICAL' && menu.layoutSizingHorizontal==='FIXED' && menu.layoutSizingVertical==='HUG' && near(menu.width,220) &&
    ['paddingLeft','paddingRight','paddingTop','paddingBottom'].every(k=>near(menu[k],pad)) && near(menu.itemSpacing,xs/2) &&
    near(menu.height,2*pad+2*height+xs/2) && shapeOK(menu,'menu','kit/popup-bg','kit/popup-border') && rows.length===2 &&
    rowOK(rows[0],'Open',220-2*pad,false) && rowOK(rows[1],'Save',220-2*pad,false) && near(rows[0].x,pad) && near(rows[0].y,pad) && near(rows[1].y,rows[0].y+height+xs/2);
  const tcut=value('shape/chamfer')>0 && String(value('shape/chamfered-corners')).includes('1');
  const tinset=!tonal && !tcut ? bw : 0;
  const label=tip?.children?.find(n=>n.type==='TEXT');
  const tipOK=tip?.layoutMode==='HORIZONTAL' && tip.layoutSizingHorizontal==='HUG' && tip.layoutSizingVertical==='HUG' &&
    near(tip.paddingLeft,sm+tinset) && near(tip.paddingRight,sm+tinset) && near(tip.paddingTop,(tonal?0:xs)+tinset) && near(tip.paddingBottom,(tonal?0:xs)+tinset) &&
    label?.characters==='Tooltip' && near(label.fontSize,value('font/size/sm')) && label.lineHeight?.unit==='PERCENT' && near(label.lineHeight.value,(1+Math.sqrt(5))*50) &&
    bound(label,'fills','kit/tooltip-fg') && near(label.x,sm+tinset) && near(tip.width,label.width+2*(sm+tinset)) &&
    near(tip.height,Math.max(tonal?value('size/icon'):0,label.height+2*((tonal?0:xs)+tinset))) &&
    shapeOK(tip,tonal?'tooltip':null,'kit/tooltip-bg',tonal?null:'color/border-strong');
  if (!menuOK || !rowOK(item,'Copy',200,true) || !tipOK) errors.push(`${system}: Menu, MenuItem or Tooltip geometry or exported paint differs from gpui`);
}
return errors;
