// Executed inside OpenPencil with FONT_SYSTEM injected; tests also use mock nodes.
// Only these comparison fixtures opt in to theme fonts; other frames remain unchanged.
const errors = [];
const collection = figma.variables.getLocalVariableCollections().find((c) => c.name === FONT_SYSTEM);
const vars = figma.variables.getLocalVariables();
const family = (role) => vars.find((v) => v.variableCollectionId === collection?.id && v.name === `font/family/${role}`)?.valuesByMode[collection?.defaultModeId]?.split(',')[0].trim();
const pageName = `${FONT_SYSTEM[0].toUpperCase()}${FONT_SYSTEM.slice(1)} / Components`;
const page = figma.root.children.find((p) => p.name === pageName);
const frame = (name) => page?.children.find((n) => n.type === 'FRAME' && n.name === name);
const isFont = (text, role) => Boolean(family(role)) && text?.fontName?.family === family(role) && text.fontName.style === 'Regular';
const heading = frame('Heading / Text / Label')?.children || [];
const mono = frame('Mono / Muted')?.children || [];
const kbd = frame('Kbd')?.children.find((n) => n.type === 'TEXT');
const tags = frame('Tag')?.children || [];
if (heading.length !== 4 || !isFont(heading[0], 'display') || !isFont(heading[1], 'body') || !isFont(heading[2], 'body') || !isFont(heading[3], 'mono') ||
    mono.length !== 2 || !isFont(mono[0], 'mono') || !isFont(mono[1], 'body') || !isFont(kbd, 'mono') ||
    tags.length !== 4 || !tags.every((tag) => isFont(tag.children.find((n) => n.type === 'TEXT'), 'body'))) {
  errors.push(`${FONT_SYSTEM}: theme fonts do not match gpui's first family for every opted-in fixture`);
}
return errors;
