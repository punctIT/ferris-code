const REACH = 6, MOST_AROUND = 80;
const middle = (from, size) => from + size / 2;

function linesOf(boxes) {
  const across = [], down = [];
  for (const { left, top, wide, tall } of boxes) {
    for (const at of [left, middle(left, wide), left + wide]) across.push({ at, from: top, to: top + tall });
    for (const at of [top, middle(top, tall), top + tall]) down.push({ at, from: left, to: left + wide });
  }
  return { across, down };
}

function linesAround(page, part) {
  const around = part.parentElement, boxes = [{ left: 0, top: 0, wide: page.wide, tall: page.tall }];
  const others = around ? [around, ...around.children, ...(around.parentElement ? around.parentElement.children : [])] : [];
  for (const other of others.slice(0, MOST_AROUND)) {
    if (other === part || !other.hasAttribute('data-ferris')) continue;
    const box = rectOf(other);
    if (box.wide && box.tall) boxes.push(box);
  }
  return linesOf(boxes.map(box => ({ ...box, left: box.left + page.x, top: box.top + page.y })));
}

const linesBeside = page => linesOf([...pages.values()].filter(other => other !== page).map(boxOf));

function nearest(lines, places) {
  let best = null;
  for (const line of lines) {
    for (const place of places) {
      const by = line.at - place;
      if (Math.abs(by) <= REACH / view.z && (!best || Math.abs(by) < Math.abs(best.by))) best = { by, line };
    }
  }
  return best;
}

function snap(lines, { left, top, wide, tall }, edges = { across: [0, 0.5, 1], down: [0, 0.5, 1] }) {
  const across = nearest(lines.across, edges.across.map(part => left + wide * part));
  const down = nearest(lines.down, edges.down.map(part => top + tall * part));
  const reach = (line, from, size) => ({ ...line, from: Math.min(line.from, from), to: Math.max(line.to, from + size) });
  return {
    x: across ? across.by : 0,
    y: down ? down.by : 0,
    guides: {
      across: across && reach(across.line, top, tall),
      down: down && reach(down.line, left, wide),
    },
  };
}
