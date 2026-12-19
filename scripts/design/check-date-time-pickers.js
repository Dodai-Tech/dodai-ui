// Static DatePicker month grid and TimePicker geometry subsets; panel paints and interactions are unchecked.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const near = (a,b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.05;
  const bound = (n,k,name) => !!variable(name) && n?.[k]?.length === 1 && n[k][0]?.boundVariables?.color?.id === variable(name).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const find = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const child = (n,name) => n?.children?.find(c => c.name === name);
  const ctrl = value('shape/control-height'), md = value('space/md'), lg = value('space/lg');
  const sm = value('space/sm'), xs = value('space/xs'), cell = ctrl * 0.8;
  const date = find('DatePicker'), header = child(date,'Date header'), weekdays = child(date,'Date weekdays'), grid = child(date,'Date grid');
  const rows = Array.from({length:6},(_,i)=>child(grid,`Date week ${i+1}`));
  const dayOK = rows.every((r,i) => r?.children?.length===7 && near(r.itemSpacing,0) && r.children.every((d,j) => {
    const number = i * 7 + j - 5, label = d?.children?.find(n=>n.type==='TEXT');
    return near(d.width,cell) && near(d.height,cell) && (number < 1 || number > 31 ? !label :
      d.name===`Date day ${number}` && label?.characters===String(number) && near(label.fontSize,value('font/size/md')) &&
      bound(label,'fills',number===12?'button/primary-idle-fg':'button/ghost-idle-fg'));
  }));
  const weekdaysOK = weekdays?.children?.length===7 && weekdays.children.every((d,i)=>near(d.width,cell) &&
    d.children?.[0]?.characters===['Mo','Tu','We','Th','Fr','Sa','Su'][i] &&
    near(d.children[0].fontSize,value('font/size/sm')) && bound(d.children[0],'fills','color/text-muted'));
  const selected = rows[2]?.children?.[3];
  const selectedShape = selected?.children?.find(n=>n.type==='VECTOR') || selected;
  const dateOK = date?.layoutMode==='VERTICAL' && ['paddingLeft','paddingRight','paddingTop','paddingBottom'].every(k=>near(date[k],md)) && near(date.itemSpacing,sm) &&
    near(header?.width,cell*7) && near(header?.height,ctrl) && weekdaysOK && grid?.layoutMode==='VERTICAL' && near(grid.itemSpacing,xs/2) && dayOK &&
    bound(selectedShape,'fills','button/primary-idle-bg');
  if (!dateOK) errors.push(`${system}: DatePicker static month geometry or ink differs`);
  const time = find('TimePicker'), tonal = !!value('look/tonal'), readouts = child(time,'Time readouts'), dial = child(time,'Time dial'), steppers = child(time,'Time steppers');
  const p = tonal ? lg : md;
  let timeOK = time?.layoutMode==='VERTICAL' && ['paddingLeft','paddingRight','paddingTop','paddingBottom'].every(k=>near(time[k],p));
  if (tonal) {
    const hour=child(readouts,'Time 10'), minute=child(readouts,'Time 30'), face=dial?.children?.find(n=>n.type==='ELLIPSE');
    timeOK = timeOK && near(time.itemSpacing,lg) && near(readouts?.itemSpacing,xs) &&
      [hour,minute].every(n=>near(n?.width,96) && near(n?.height,80) && near(n?.cornerRadius,8)) &&
      bound(hour,'fills','color/primary') && bound(minute,'fills','color/surface-raised') &&
      near(hour?.children?.[0]?.fontSize,56) && bound(hour?.children?.[0],'fills','color/on-primary') &&
      near(minute?.children?.[0]?.fontSize,56) && bound(minute?.children?.[0],'fills','color/text') &&
      near(dial?.width,256) && near(dial?.height,256) && near(face?.width,256) && near(face?.height,256) && bound(face,'fills','color/surface-raised');
  } else {
    const cols = steppers?.children?.filter(n=>n.type==='FRAME') || [];
    timeOK = timeOK && near(steppers?.itemSpacing,sm) && cols.length===2 && cols.every((col,i)=>{
      const digits=child(col,`Time ${i===0?'10':'30'}`);
      return near(col.itemSpacing,xs) && col.children?.length===3 && near(col.children[0].width,ctrl) && near(col.children[0].height,ctrl) &&
        near(col.children[2].width,ctrl) && near(col.children[2].height,ctrl) && near(digits?.width,ctrl*1.6) && near(digits?.height,ctrl*1.4) && bound(digits,'fills','color/surface-raised') &&
        near(digits?.children?.[0]?.fontSize,value('font/size/xl')) && digits?.children?.[0]?.characters===(i===0?'10':'30');
    });
  }
  if (!timeOK) errors.push(`${system}: TimePicker static geometry or exported paint differs`);
}
return errors;
