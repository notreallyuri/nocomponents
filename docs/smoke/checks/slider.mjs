import { demo } from '../cdp.mjs';

export default async (t) => {
  const th = `${demo('[role=slider]')}[0]`;
  const v0 = Number(await t.attr(th, 'aria-valuenow'));
  t.ok('has min and max', (await t.attr(th, 'aria-valuemin')) !== null && (await t.attr(th, 'aria-valuemax')) !== null);
  t.expect('a plain slider is not marked inverted', await t.attr(th, 'data-inverted'), null);
  await t.focus(th);
  await t.key('ArrowRight');
  await t.key('ArrowRight');
  const v1 = Number(await t.attr(th, 'aria-valuenow'));
  t.ok(`arrow keys raise the value (${v0} -> ${v1})`, v1 > v0);
  await t.key('ArrowLeft');
  t.expect('ArrowLeft lowers it by one step', Number(await t.attr(th, 'aria-valuenow')) < v1, true);

  const inverted = demo('[role=slider][data-inverted=true]');
  const vth = `${inverted}[0]`;
  const hth = `${inverted}[1]`;
  const box = (sel) =>
    t.ev(`(() => { const b = (${sel}).closest('[data-slot=slider]').querySelector('[data-slot=slider-track]').getBoundingClientRect(); return { x: b.x, y: b.y, w: b.width, h: b.height }; })()`);
  const thumb = (sel) =>
    t.ev(`(() => { const b = (${sel}).getBoundingClientRect(); return { x: b.x + b.width / 2, y: b.y + b.height / 2 }; })()`);
  const now = async (sel) => Number(await t.attr(sel, 'aria-valuenow'));

  t.ok('both inverted sliders are on the page', await t.exists(vth) && await t.exists(hth));
  t.expect('the root is marked inverted too', await t.ev(`(${vth}).closest('[data-slot=slider]').dataset.inverted`), 'true');
  t.expect('the range is marked inverted', await t.ev(`(${vth}).closest('[data-slot=slider]').querySelector('[data-slot=slider-range]').dataset.inverted`), 'true');
  t.expect('the vertical one is vertical', await t.attr(vth, 'aria-orientation'), 'vertical');
  t.expect('aria-valuemin is still the value 1', await t.attr(vth, 'aria-valuemin'), '1');
  t.expect('aria-valuemax is still the value 24', await t.attr(vth, 'aria-valuemax'), '24');

  await t.focus(vth);
  await t.key('Home');
  let b = await box(vth);
  let p = await thumb(vth);
  t.expect('Home is the minimum', await now(vth), 1);
  t.ok(`vertical: the minimum sits at the top (${Math.round(p.y - b.y)}px down a ${Math.round(b.h)}px track)`, p.y - b.y < 4);
  await t.key('End');
  p = await thumb(vth);
  t.expect('End is the maximum', await now(vth), 24);
  t.ok('vertical: the maximum sits at the bottom', b.y + b.h - p.y < 4);

  await t.key('Home');
  await t.key('ArrowDown');
  t.expect('vertical: ArrowDown raises the value', await now(vth), 2);
  await t.key('ArrowUp');
  t.expect('vertical: ArrowUp lowers it', await now(vth), 1);
  await t.key('ArrowRight');
  t.expect('vertical: ArrowRight keeps raising it', await now(vth), 2);

  b = await box(vth);
  await t.clickAt(b.x + b.w / 2, b.y + b.h * 0.9);
  t.ok(`vertical: a press near the bottom picks a high page (${await now(vth)})`, (await now(vth)) >= 20);
  await t.clickAt(b.x + b.w / 2, b.y + b.h * 0.1);
  t.ok(`vertical: a press near the top picks a low page (${await now(vth)})`, (await now(vth)) <= 5);
  const range = await t.ev(`(() => { const r = (${vth}).closest('[data-slot=slider]').querySelector('[data-slot=slider-range]').getBoundingClientRect(); return { top: r.top, h: r.height }; })()`);
  p = await thumb(vth);
  t.ok('vertical: the range runs from the top to the thumb', Math.abs(range.top - b.y) < 2 && Math.abs(range.top + range.h - p.y) < 3);

  await t.focus(hth);
  await t.key('Home');
  b = await box(hth);
  p = await thumb(hth);
  t.ok('horizontal: the minimum sits at the right', b.x + b.w - p.x < 4);
  await t.key('ArrowLeft');
  t.expect('horizontal: ArrowLeft raises the value', await now(hth), 1);
  await t.key('ArrowRight');
  t.expect('horizontal: ArrowRight lowers it', await now(hth), 0);
  await t.key('ArrowLeft');
  await t.key('ArrowLeft');
  t.expect('horizontal: and ArrowLeft raises it again', await now(hth), 2);
  await t.key('ArrowUp');
  t.expect('horizontal: ArrowUp keeps raising it', await now(hth), 3);

  await t.clickAt(b.x + b.w * 0.1, b.y + b.h / 2);
  t.ok(`horizontal: a press near the left picks a high value (${await now(hth)})`, (await now(hth)) >= 85);
  await t.clickAt(b.x + b.w * 0.9, b.y + b.h / 2);
  t.ok(`horizontal: a press near the right picks a low value (${await now(hth)})`, (await now(hth)) <= 15);
};
