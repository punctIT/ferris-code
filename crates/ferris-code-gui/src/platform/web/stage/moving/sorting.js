const ROWS = /flex|grid|table-row/;

function runsAcross(part) {
  const { display, flexDirection } = lookOf(part.parentElement);
  if (display.includes('flex')) return flexDirection.startsWith('row');
  return ROWS.test(display) || lookOf(part).display.startsWith('inline');
}

function neighbour(page, part, x, y) {
  let at = owner(page.frame.contentDocument.elementFromPoint(x, y));
  for (let around = at; around; around = around.parentElement) {
    if (around.parentElement === part.parentElement) at = around;
  }
  if (!at || at === part || part.contains(at) || at.contains(part) || isGround(page, at)) return null;
  const { left, top, wide, tall } = rectOf(at);
  const isAfter = runsAcross(at) ? x > left + wide / 2 : y > top + tall / 2;
  const isThere = (isAfter ? at.nextElementSibling : at.previousElementSibling) === part;
  return isThere ? null : { at, isAfter };
}

function sortPart(page, part) {
  const on = rectOf(part), before = shiftOf(part), place = [part.previousSibling, part.nextSibling];
  const from = hand.from.map((at, side) => at - [page.x, page.y][side]);
  part.style.pointerEvents = 'none';
  const follow = ([x, y]) => {
    part.style.translate = 'none';
    const now = rectOf(part);
    part.style.translate = `${on.left + x - now.left}px ${on.top + y - now.top}px`;
  };
  return {
    kind: 'move',
    move(by) {
      const beside = neighbour(page, part, from[0] + by[0], from[1] + by[1]);
      if (beside) beside.at[beside.isAfter ? 'after' : 'before'](part);
      follow(by);
      draw();
    },
    end() {
      part.style.pointerEvents = '';
      if (place[0] === part.previousSibling && place[1] === part.nextSibling) {
        part.style.translate = '';
        if (before[0] || before[1]) part.style.translate = `${before[0]}px ${before[1]}px`;
        return draw();
      }
      wear(part, { translate: '' });
      const known = sibling => sibling && sibling.hasAttribute('data-ferris') ? sibling : null;
      const next = known(part.nextElementSibling), beside = next || known(part.previousElementSibling);
      settle(page);
      if (!beside) return keep(page);
      const [{ part: number, rules }] = takeLooks();
      tell({ Placed: { part: number, rules, beside: numberOf(beside), after: !next } }, page);
    },
  };
}
