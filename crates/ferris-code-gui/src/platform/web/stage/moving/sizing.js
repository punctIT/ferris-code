const SMALLEST = 8, LETTERS = [6, 400];

function wanted(on, side, [x, y], keeps) {
  const west = side.includes('w'), north = side.includes('n');
  let wide = on.wide + (west ? -x : side.includes('e') ? x : 0);
  let tall = on.tall + (north ? -y : side.includes('s') ? y : 0);
  if (keeps) {
    const by = Math.max(SMALLEST / Math.min(on.wide, on.tall), (wide / on.wide + tall / on.tall) / 2);
    [wide, tall] = [on.wide * by, on.tall * by];
  }
  [wide, tall] = [Math.max(SMALLEST, wide), Math.max(SMALLEST, tall)];
  return { left: west ? on.left + on.wide - wide : on.left, top: north ? on.top + on.tall - tall : on.top, wide, tall };
}

function edgesOf(side) {
  const at = (first, last) => side.includes(first) ? [0] : side.includes(last) ? [1] : [];
  return { across: at('w', 'e'), down: at('n', 's') };
}

function sizePart({ page, part, kind }, side) {
  const isCorner = side.length === 2, isWords = kind === 'words', keeps = isCorner && kind !== 'box';
  const were = standing(part), changesWidth = isCorner || 'ew'.includes(side);
  const changesHeight = !isWords && (isCorner || 'ns'.includes(side));
  loosen(part);
  wear(part, { 'box-sizing': 'border-box', ...isInAFlex(part) && { flex: 'none' } });
  const on = rectOf(part), lines = linesAround(page, part), edges = edgesOf(side);
  const letters = parseFloat(lookOf(part).fontSize), [x, y] = shiftOf(part);
  return {
    kind: side,
    move(by, { isFree }) {
      const free = wanted(on, side, by, keeps);
      const box = { ...free, left: free.left + page.x, top: free.top + page.y };
      const snapped = isFree || keeps ? unsnapped : snap(lines, box, edges);
      const to = wanted(on, side, [by[0] + snapped.x, by[1] + snapped.y], keeps), rules = {};
      if (isWords && isCorner) rules['font-size'] = pixels(between(letters * to.wide / on.wide, LETTERS));
      if (changesWidth) roomFor(part, rules, 'width', to.wide);
      if (changesHeight) roomFor(part, rules, 'height', to.tall);
      wear(part, rules);
      steady(were);
      if (!adjusts || isFloating(part)) stay(to);
      const now = rectOf(part);
      drawGuides(snapped.guides);
      say(isWords && isCorner ? rules['font-size'] : `${Math.round(now.wide)} × ${Math.round(now.tall)}`);
      draw();
    },
    end() {
      settle(page);
      keep(page);
    },
  };

  function stay(to) {
    shiftTo(part, x, y);
    const now = rectOf(part), top = isWords && side.includes('n') ? on.top + on.tall - now.tall : to.top;
    shiftTo(part, x + to.left - now.left, y + top - now.top);
  }
}
