// Default unselected Table, DataTable and TreeView geometry; container shape and controls are schematic.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = name => vars.find(v => v.variableCollectionId === collection?.id && v.name === name);
  const value = name => variable(name)?.valuesByMode[collection?.defaultModeId];
  const near = (a,b) => typeof a === 'number' && typeof b === 'number' && Number.isFinite(a) && Number.isFinite(b) && Math.abs(a-b) < 0.05;
  const bound = (node,key,name) => !!variable(name) && node?.[key]?.length === 1 && node[key][0]?.boundVariables?.color?.id === variable(name).id;
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const find = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const named = (n,name) => n?.children?.find(c => c.name === name);
  const all = (n,name) => n?.children?.filter(c => c.name === name) || [];
  const xs = value('space/xs'), sm = value('space/sm'), md = value('space/md'), ctrl = value('shape/control-height');
  const icon = value('size/icon-sm'), fs = value('font/size/sm'), fm = value('font/size/md'), fx = value('font/size/xs');
  const upper = value('font/label-case') === 'uppercase';
  const textOK = (n,s,size,ink,formatted) => n?.type === 'TEXT' && n.characters === s && near(n.fontSize,size) && bound(n,'fills',ink) &&
    n.textCase === (formatted && upper ? 'UPPER' : 'ORIGINAL') && n.lineHeight?.unit === 'PERCENT' && near(n.lineHeight.value,(1+Math.sqrt(5))*50);
  const tableOK = (table,isData) => {
    const w=isData?420:320, gutter=isData?40:0, widths=isData?[140,140,w-2*md-320]:[(w-2*md)/2,(w-2*md)/2];
    const labels=isData?['Name','Status','Qty']:['Name','Qty'];
    const content=isData?[['Alpha','Active','3'],['Beta','Paused','9'],['Gamma','Active','4']]:[['Alpha','3'],['Beta','9']];
    const head=named(table,'Table header'), body=isData?named(table,'Table viewport'):table, rows=all(body,'Table row');
    const cellsOK=(row,strings,header)=> {
      let x=md+gutter;
      const cells=all(row,'Table cell');
      return cells.length===strings.length && cells.every((cell,i)=>{
        const ok=near(cell.x,x+xs) && textOK(cell,strings[i],header?fs:fm,header?'color/text-muted':'color/text',header);
        x+=widths[i]; return ok;
      });
    };
    const rowsOK=rows.length===content.length && rows.every((r,i)=>{
      const line=named(r,'Table row rule');
      return near(r.width,w) && near(r.height,ctrl) && near(r.x,0) && near(r.y,(isData?0:ctrl*0.85)+i*ctrl) && bound(r,'fills','kit/row-off-bg') &&
        line?.type==='RECTANGLE' && near(line.x,0) && near(line.y,0) && near(line.width,w) && near(line.height,1) && bound(line,'fills','color/border') && cellsOK(r,content[i],false);
    });
    const foot=isData?named(table,'Table footer'):null, count=named(foot,'Table footer count'), selected=named(foot,'Table footer selected');
    const dataOK=!isData || (body && near(body.width,w) && near(body.height,280) && near(body.y,ctrl*0.85) &&
      foot && near(foot.width,w) && near(foot.height,ctrl*0.85) && near(foot.y,ctrl*0.85+280) && bound(foot,'fills','color/surface-raised') &&
      textOK(count,'3 of 3 rows',fx,'color/text-muted',false) && near(count.x,md) && textOK(selected,'0 selected',fx,'color/text-muted',false));
    return table?.layoutMode==='VERTICAL' && near(table.width,w) && near(table.itemSpacing,0) && head && near(head.x,0) && near(head.y,0) && near(head.width,w) &&
      near(head.height,ctrl*0.85) && bound(head,'fills','color/surface-raised') && cellsOK(head,labels,true) && rowsOK && dataOK;
  };
  const tree=find('TreeView'), rows=all(tree,'Tree row'), labels=['src','lib.rs','main.rs','docs'], depths=[0,1,1,0];
  const treeOK=tree?.layoutMode==='VERTICAL' && near(tree.width,200) && near(tree.itemSpacing,0) && rows.length===4 && rows.every((row,i)=>{
    const slot=named(row,'Tree chevron slot'), label=named(row,'Tree label'), x=sm+depths[i]*16;
    return near(row.width,200) && near(row.height,ctrl*0.8) && near(row.x,0) && near(row.y,i*ctrl*0.8) && bound(row,'fills','kit/row-off-bg') &&
      slot && near(slot.x,x) && near(slot.width,icon) && near(slot.height,icon) && textOK(label,labels[i],fm,'color/text',false) && near(label.x,x+icon+xs);
  });
  if (!tableOK(find('Table'),false)) errors.push(`${system}: Table default header or rows differ`);
  if (!tableOK(find('DataTable'),true)) errors.push(`${system}: DataTable default header, viewport, rows or footer differ`);
  if (!treeOK) errors.push(`${system}: TreeView unselected row geometry differs`);
}
return errors;
