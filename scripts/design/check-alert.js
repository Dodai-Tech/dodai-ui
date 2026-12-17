// Executed inside OpenPencil after the build, and against mock nodes in the script tests.
// gpui's Alert (dodai-gpui feedback.rs, `Alert::build` and `alert_style`): padding `spacing.md`
// across and `spacing.sm + 2` down, a `spacing.md` gap, an icon box of `size/icon-sm + spacing.xs / 2`
// at the top (`items_start`), a title at `font/size/md`, a message at `font/size/sm` with 0.85
// opacity, both in the alert's own foreground (`Theme::alert(tone, banner).foreground`, exported as
// `kit/alert-<tone>-fg`; a design may differ from `palette.text`), and no fixed height: the alert
// hugs its text. This checks the Alert fixture's geometry, type and ink only, not the font metrics
// the renderer chooses.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
const texts = (n) => (n.type === 'TEXT' ? [n] : (n.children || []).flatMap(texts));
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find((c) => c.name.toLowerCase() === system.toLowerCase());
  const variable = (name) => vars.find((v) => v.variableCollectionId === collection?.id && v.name === name);
  const value = (name) => variable(name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find((p) => p.name === `${system} / Feedback`);
  const alerts = page?.children.find((n) => n.name === 'Alert')?.children || [];
  const bound = (node, ref) => Boolean(ref) && node.fills?.[0]?.boundVariables?.color?.id === ref.id;
  const ok = (alert) => {
    const tone = alert.name.replace('Tone=', '').toLowerCase();
    const ink = variable(`kit/alert-${tone}-fg`);
    const icon = alert.children.find((n) => n.name === 'Icon' && n.type === 'FRAME');
    const title = texts(alert).find((n) => n.characters.endsWith(' title'));
    const message = texts(alert).find((n) => n.characters === 'Message body');
    return alert.width === 320 && alert.layoutSizingHorizontal === 'FIXED' &&
      alert.layoutSizingVertical === 'HUG' && alert.counterAxisAlignItems === 'MIN' &&
      alert.itemSpacing === value('space/md') &&
      alert.paddingLeft === value('space/md') && alert.paddingRight === value('space/md') &&
      alert.paddingTop === value('space/sm') + 2 && alert.paddingBottom === value('space/sm') + 2 &&
      Boolean(icon) && icon.width === value('size/icon-sm') + value('space/xs') / 2 &&
      icon.height === value('size/icon-sm') &&
      Boolean(title) && title.fontSize === value('font/size/md') &&
      title.textCase === (value('font/label-case') === 'uppercase' ? 'UPPER' : 'ORIGINAL') && bound(title, ink) &&
      Boolean(message) && message.fontSize === value('font/size/sm') && Math.abs(message.opacity - 0.85) < 0.001 &&
      bound(message, ink);
  };
  if (alerts.length !== 4 || !alerts.every(ok)) {
    errors.push(`${system}: Alert padding, gap, icon box, width, height, type or foreground differ from gpui`);
  }
}
return errors;
