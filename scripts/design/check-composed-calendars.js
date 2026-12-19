// Default March 2026 composite layout subsets; panel paints and motion are intentionally unchecked.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.05;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const value = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const ink = (n,k) => !!variable(k) && n?.fills?.length === 1 && n.fills[0]?.boundVariables?.color?.id === variable(k).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const find = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const sm=value('space/sm'), md=value('space/md'), xs=value('space/xs'), ctrl=value('shape/control-height'), tonal=value('look/tonal') === true;
  const text = (n,s) => n?.type === 'TEXT' && n.name === 'Composite caption' && n.characters === s && near(n.fontSize,value('font/size/sm')) && ink(n,'color/text-muted');
  const dateOK = n => {
    const grid=n?.children?.find(c=>c.name==='Date grid'), week=grid?.children?.find(c=>c.name==='Date week 3');
    const day=week?.children?.find(c=>c.name==='Date day 12');
    const label=day?.children?.find(c=>c.type==='TEXT');
    return n?.name === 'Composite date' && grid?.children?.length===6 && week?.children?.length===7 && near(day?.width,ctrl*.8) && label?.characters==='12' && ink(label,'button/ghost-idle-fg');
  };
  const timeOK = n => {
    if (n?.name !== 'Composite time' || n.layoutMode !== 'VERTICAL') return false;
    if (tonal) {
      const head=n.children?.find(c=>c.name==='Time readouts'), tiles=head?.children?.filter(c=>c.type==='FRAME');
      return tiles?.length===2 && tiles.every(t=>t.name==='Time 00' && near(t.width,96) && near(t.height,80) && t.children?.[0]?.characters==='00') && near(n.children?.find(c=>c.name==='Time dial')?.width,256);
    }
    const row=n.children?.find(c=>c.name==='Time steppers'), columns=row?.children?.filter(c=>c.type==='FRAME');
    return columns?.length===2 && near(row.itemSpacing,sm) && columns.every(c=>{const d=c.children?.find(x=>x.name==='Time 00'); return near(d?.width,ctrl*1.6) && near(d?.height,ctrl*1.4) && d?.children?.[0]?.characters==='00';});
  };
  const panel = n => n?.layoutMode==='VERTICAL' && near(n.itemSpacing,sm) && ['paddingLeft','paddingRight','paddingTop','paddingBottom'].every(k=>near(n[k],sm)) && n.children?.length===3;
  const one=find('DateTimePicker');
  if (!panel(one) || !dateOK(one.children[0]) || !timeOK(one.children[1]) || !text(one.children[2],'00:00')) errors.push(`${system}: DateTimePicker default composition differs`);
  const range=find('DateTimeRangePicker'), row=range?.children?.[1], pair=row?.children;
  const timesOK=row?.name==='Range times' && row.layoutMode==='HORIZONTAL' && near(row.itemSpacing,md) && pair?.length===2 && pair.every((c,i)=>c.name===`${i?'End':'Start'} time` && c.layoutMode==='VERTICAL' && near(c.itemSpacing,xs) && c.children?.length===2 && text(c.children[0],i?'End':'Start') && timeOK(c.children[1]));
  if (!panel(range) || !dateOK(range.children[0]) || !timesOK || !text(range.children[2],'pick the start day, then the end day')) errors.push(`${system}: DateTimeRangePicker default composition differs`);
}
return errors;
