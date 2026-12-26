const straight = ([x, y]) => Math.abs(x) > Math.abs(y) ? [x, 0] : [0, y];
const unsnapped = { x: 0, y: 0, guides: null };

function carryPart(page, part) {
  const were = standing(part);
  loosen(part);
  steady(were);
  const on = rectOf(part), [x, y] = shiftOf(part), lines = linesAround(page, part);
  return {
    kind: 'move',
    move(by, { isFree, isStraight }) {
      const to = isStraight ? straight(by) : by;
      const box = { ...on, left: page.x + on.left + to[0], top: page.y + on.top + to[1] };
      const snapped = isFree ? unsnapped : snap(lines, box);
      shiftTo(part, x + to[0] + snapped.x, y + to[1] + snapped.y);
      drawGuides(snapped.guides);
      draw();
    },
    end() {
      settle(page);
      keep(page);
    },
  };
}

function carryPage(page) {
  lookAt(page);
  fixAll();
  const [x, y] = page.at, lines = linesBeside(page);
  page.body.classList.add('carried');
  return {
    kind: 'grab',
    move(by, { isFree, isStraight }) {
      const to = isStraight ? straight(by) : by;
      const box = { ...boxOf(page), left: x + to[0], top: y + to[1] };
      const snapped = isFree ? unsnapped : snap(lines, box);
      page.at = [Math.round(box.left + snapped.x), Math.round(box.top + snapped.y)];
      [page.x, page.y] = page.at;
      lay(page);
      drawGuides(snapped.guides);
      draw();
    },
    end() {
      page.body.classList.remove('carried');
      tell({ Moved: page.at }, page);
    },
  };
}
