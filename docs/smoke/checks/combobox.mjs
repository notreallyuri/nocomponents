import { demo, section } from '../cdp.mjs';

export default async (t) => {
  const trig = `${demo('[data-slot=combobox-trigger]')}[0]`;
  t.expect('trigger starts with its placeholder', await t.text(trig), 'Select a framework…');
  await t.click(trig, 500);
  t.expect('aria-expanded', await t.attr(trig, 'aria-expanded'), 'true');
  t.expect('the search input takes focus', await t.ev(`document.activeElement.tagName + '|' + document.activeElement.placeholder`), 'INPUT|Search framework…');
  t.ok('options listed', (await t.ev(`document.querySelectorAll('[role=option]').length`)) >= 3);
  t.expect('a single choice is not multiselectable', await t.ev(`document.querySelector('[role=listbox]').hasAttribute('aria-multiselectable')`), false);
  await t.click(`document.querySelectorAll('[role=option]')[1]`, 500);
  t.expect('picking labels the trigger', await t.text(trig), 'SvelteKit');
  t.expect('and closes the list', await t.attr(trig, 'aria-expanded'), 'false');

  await t.click(trig, 500);
  t.expect('focus lands again on a second open', await t.ev(`document.activeElement.tagName + '|' + document.activeElement.placeholder`), 'INPUT|Search framework…');
  await t.key('Escape', 300);
  t.expect('Escape closes it', await t.attr(trig, 'aria-expanded'), 'false');

  const multi = section(/^Multiple/);
  const mtrig = `${multi}.querySelector('[data-slot=combobox-trigger]')`;
  const options = `[...document.querySelectorAll('[role=option]')]`;
  const option = (label) => `${options}.find((e) => e.textContent.trim() === ${JSON.stringify(label)})`;
  const chosen = `${multi}.querySelector('[data-slot=multiple-values]').textContent`;
  t.expect('the preset value is in the list', await t.ev(chosen), 'Rust');
  await t.click(mtrig, 500);
  t.expect('focus lands in the search box of a multi-select', await t.ev(`document.activeElement.tagName + '|' + document.activeElement.placeholder`), 'INPUT|Search topics…');
  t.expect('the listbox is multiselectable', await t.ev(`document.querySelector('[role=listbox]').getAttribute('aria-multiselectable')`), 'true');
  t.expect('the preset item is checked', await t.ev(`${option('Rust')}.getAttribute('aria-checked')`), 'true');
  t.expect('its indicator says checked', await t.ev(`${option('Rust')}.querySelector('[data-slot=combobox-item-indicator-root]').dataset.state`), 'checked');
  await t.click(option('WebAssembly'), 300);
  t.expect('choosing one keeps the list open', await t.attr(mtrig, 'aria-expanded'), 'true');
  await t.click(option('Accessibility'), 300);
  t.expect('and another', await t.attr(mtrig, 'aria-expanded'), 'true');
  t.expect('the values accumulate', await t.ev(chosen), 'Rust, WebAssembly, Accessibility');
  t.expect('the trigger shows chips, then a count of the rest', await t.text(mtrig), 'RustWebAssembly+1');
  await t.click(option('Rust'), 300);
  t.expect('choosing a chosen item removes it', await t.ev(chosen), 'WebAssembly, Accessibility');
  t.expect('and unchecks it', await t.ev(`${option('Rust')}.querySelector('[data-slot=combobox-item-indicator-root]').dataset.state`), 'unchecked');
  t.ok('focus is still in the search box', (await t.ev(`document.activeElement.tagName`)) === 'INPUT');
  await t.key('Escape', 300);
  t.expect('Escape closes it', await t.attr(mtrig, 'aria-expanded'), 'false');

  const marker = section(/^Custom marker/);
  const ktrig = `${marker}.querySelector('[data-slot=combobox-trigger]')`;
  const stateOf = (label) =>
    `${option(label)}.querySelector('[data-slot=combobox-item-indicator-root]').dataset.state`;
  await t.click(ktrig, 500);
  t.expect('a partial selection reads indeterminate on the all row', await t.ev(stateOf('Select all')), 'indeterminate');
  await t.click(option('Select all'), 300);
  t.expect('the all row checks every item', await t.ev(`${options}.filter((e) => e.textContent.trim() !== 'Select all').every((e) => e.getAttribute('aria-checked') === 'true')`), true);
  t.expect('and reads checked itself', await t.ev(stateOf('Select all')), 'checked');
  t.expect('the list stays open', await t.attr(ktrig, 'aria-expanded'), 'true');
  await t.key('Escape', 300);
};
