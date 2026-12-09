import { demo } from '../cdp.mjs';

export default async (t) => {
  const c = `document.querySelector('main [aria-roledescription=carousel]')`;
  t.expect('region role', await t.attr(c, 'role'), 'region');
  t.ok('has a label', !!(await t.attr(c, 'aria-label')));
  const slides = await t.ev(`[...(${c}).querySelectorAll('[aria-roledescription=slide]')].map((e) => e.getAttribute('aria-label'))`);
  t.ok('slides are labelled', slides.length > 1 && slides.every(Boolean));
  t.ok('slide labels are distinct', new Set(slides).size === slides.length);

  const next = `${demo('[data-slot=carousel-next]')}[0]`;
  const scroller = `(() => { const c = ${c}; return [...c.querySelectorAll('*')].find((e) => e.scrollWidth > e.clientWidth + 1 && getComputedStyle(e).overflowX !== 'visible') })()`;
  t.ok('a scroller exists', await t.exists(scroller));
  const a = await t.ev(`Math.round((${scroller}).scrollLeft)`);
  await t.click(next, 100);
  await t.settle('next scrolls the track', `Math.round((${scroller}).scrollLeft) > ${a}`, true, 3000);

  const strip = `${demo('[aria-roledescription=carousel][aria-label="Card strip"]')}[0]`;
  const track = `(${strip}).querySelector('[data-slot=carousel-content]')`;
  const has = (el, name) => `(${el}).hasAttribute(${JSON.stringify(name)})`;
  t.ok('the strip is there', await t.exists(strip));

  t.expect('starts at the start', await t.ev(has(strip, 'data-at-start')), true);
  t.expect('not at the end yet', await t.ev(has(strip, 'data-at-end')), false);
  t.expect('overflows', await t.ev(has(strip, 'data-overflowing')), true);
  t.expect('the content carries the edges too', await t.ev(has(track, 'data-at-start')), true);
  t.expect('previous is disabled at the start', await t.ev(`(${strip}).querySelector('[data-slot=carousel-previous]').disabled`), true);

  const slideWidth = await t.ev(`(${strip}).querySelector('[data-carousel-item]').getBoundingClientRect().width`);
  const first = await t.ev(`Math.round((${track}).scrollLeft)`);
  await t.click(`(${strip}).querySelector('[data-slot=carousel-next]')`, 100);
  await t.settle('a page steps past one slide', `(${track}).scrollLeft > ${first} + ${slideWidth} * 1.5`, true, 3000);
  await t.settle('the start edge clears', has(strip, 'data-at-start'), false, 3000);

  await t.sleep(700);

  // Whole slides only: wherever a page stops, the slide at the start is flush with the track.
  const flush = await t.ev(`(() => {
    const items = [...(${strip}).querySelectorAll('[data-carousel-item]')];
    const edge = (${track}).getBoundingClientRect().left;
    return Math.min(...items.map((i) => Math.abs(i.getBoundingClientRect().left - edge)));
  })()`);
  t.ok('a page lands on a slide start', flush < 2);

  let guard = 0;
  while (guard++ < 10 && !(await t.ev(has(strip, 'data-at-end')))) {
    await t.click(`(${strip}).querySelector('[data-slot=carousel-next]')`, 100);
    await t.sleep(700);
  }
  t.expect('the end edge is reached', await t.ev(has(strip, 'data-at-end')), true);
  t.expect('next is disabled at the end', await t.ev(`(${strip}).querySelector('[data-slot=carousel-next]').disabled`), true);
  t.expect('previous is available at the end', await t.ev(`(${strip}).querySelector('[data-slot=carousel-previous]').disabled`), false);
};
