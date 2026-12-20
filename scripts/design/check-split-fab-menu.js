// Closed primary SplitButton and expanded FabMenu static layout subsets; not a visual or state check.
const errors = [];
const cols = figma.variables.getLocalVariableCollections(), vars = figma.variables.getLocalVariables();
const near = (a,b) => typeof a === 'number' && Number.isFinite(a) && Math.abs(a-b) < 0.06;
for (const system of ['Cyberpunk','Dodai','Material','Neobrutalism','Swiss']) {
  const col = cols.find(c => c.name.toLowerCase() === system.toLowerCase());
  const variable = n => vars.find(v => v.variableCollectionId === col?.id && v.name === n);
  const val = n => variable(n)?.valuesByMode[col?.defaultModeId];
  const bound = (n,ink) => !!variable(ink) && n?.fills?.length === 1 && n.fills[0]?.boundVariables?.color?.id === variable(ink).id;
  const inked = (n,ink) => {
    const own = [...(n?.fills || []), ...(n?.strokes || [])].map(p => p.boundVariables?.color?.id);
    const sub = (n?.children || []).map(x => inked(x,ink));
    return { found: own.length > 0 || sub.some(x => x.found), ok: own.every(id => id === variable(ink)?.id) && sub.every(x => x.ok) };
  };
  const iconOK = (icon,size,ink) => {
    const color=inked(icon,ink);
    return near(icon?.width,size) && near(icon?.height,size) && color.found && color.ok;
  };
  const page = figma.root.children.find(p => p.name === `${system} / Components`);
  const get = name => page?.children.find(n => n.name === name && n.type === 'FRAME');
  const ctrl=val('shape/control-height'), tonal=!!val('look/tonal'), sm=val('space/sm'), md=val('space/md'), lg=val('space/lg'), fs=val('font/size/md');
  const textCase=val('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL';
  const split=get('SplitButton'), [lead,toggle]=split?.children || [], label=lead?.children?.[0], arrow=toggle?.children?.[0];
  const splitOK=split?.layoutMode==='HORIZONTAL' && split.children.length===2 && near(split.itemSpacing,tonal?2:4) &&
    lead?.name==='Split lead' && near(lead.height,ctrl) && bound(lead,'button/primary-idle-bg') &&
    label?.name==='Split label' && label.characters==='Save' && near(label.fontSize,fs) && label.textCase===textCase && bound(label,'button/primary-idle-fg') &&
    toggle?.name==='Split toggle' && near(toggle.width,48) && near(toggle.height,ctrl) && near(toggle.paddingLeft,0) && near(toggle.paddingRight,0) &&
    near(toggle.x,lead.x+lead.width+(tonal?2:4)) && bound(toggle,'button/primary-idle-bg') &&
    arrow?.name==='Split arrow' && iconOK(arrow,val('size/icon-sm'),'button/primary-idle-fg') && near(arrow.x,(48-arrow.width)/2);
  const menu=get('FabMenu'), side=tonal?56:ctrl*1.2, iconSize=tonal?24:side*0.42;
  const [first,second,main]=menu?.children || [];
  const actionOK=(action,name,i) => {
    const [icon,text]=action?.children || [];
    return action?.name==='Menu action' && near(action.height,side) && near(action.paddingLeft,md) && near(action.paddingRight,lg) && near(action.itemSpacing,sm) &&
      near(action.x,menu.width-action.width) && near(action.y,i*(side+sm+2)) &&
      icon?.name==='Action icon' && near(icon.width,iconSize) && near(icon.height,iconSize) && near(icon.x,md) &&
      text?.name==='Action label' && text.characters===name && near(text.fontSize,fs) && text.textCase===textCase && near(text.x,md+iconSize+sm);
  };
  const close=main?.children?.[0];
  const menuOK=menu?.layoutMode==='VERTICAL' && menu.children.length===3 && near(menu.itemSpacing,sm+2) &&
    actionOK(first,'Photo',0) && actionOK(second,'File',1) &&
    main?.name==='Menu main' && near(main.width,side) && near(main.height,side) && near(main.x,menu.width-side) && near(main.y,2*(side+sm+2)) &&
    bound(main,'kit/fab-bg') && close?.name==='Menu close icon' && iconOK(close,iconSize,'kit/fab-fg') && near(close.x,(side-iconSize)/2);
  if (!splitOK) errors.push(`${system}: SplitButton closed static subset differs`);
  if (!menuOK) errors.push(`${system}: FabMenu expanded static subset differs`);
}
return errors;
