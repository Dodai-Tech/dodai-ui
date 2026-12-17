// Executed inside OpenPencil after the build, and against mock nodes in the script tests.
// gpui's badge label is the `size_xs` token (`text_size(size_xs)` in dodai-gpui data.rs), not a
// literal size. This checks that the label size of the Feedback Badge set is that token.
const errors = [];
const collections = figma.variables.getLocalVariableCollections();
const vars = figma.variables.getLocalVariables();
for (const system of ['Cyberpunk', 'Dodai', 'Material', 'Neobrutalism', 'Swiss']) {
  const collection = collections.find((c) => c.name.toLowerCase() === system.toLowerCase());
  const value = (name) => vars.find((v) => v.variableCollectionId === collection?.id && v.name === name)?.valuesByMode[collection?.defaultModeId];
  const page = figma.root.children.find((p) => p.name === `${system} / Feedback`);
  const badge = page?.children.find((n) => n.name === 'Badge');
  const tones = badge?.children || [];
  const size = value('font/size/xs');
  const labels = tones.map((tone) => tone.children.find((n) => n.type === 'TEXT'));
  if (typeof size !== 'number' || tones.length !== 4 || !labels.every((label) => label && label.fontSize === size)) {
    errors.push(`${system}: Badge label size must be the font/size/xs token`);
  }
}
return errors;
