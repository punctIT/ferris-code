const AROUND = 3, SMALL = 34;
const SIDES = {
  words: ['nw', 'ne', 'se', 'sw', 'e', 'w'],
  picture: ['nw', 'ne', 'se', 'sw'],
  box: ['nw', 'ne', 'se', 'sw', 'n', 'e', 's', 'w'],
  ground: [],
};
const mark = byId('mark'), handles = new Map(), note = document.createElement('b');

for (const side of SIDES.box) {
  const handle = document.createElement('i');
  handle.dataset.side = side;
  handles.set(side, handle);
  mark.append(handle);
}
mark.append(note);

function onScreen({ left, top, wide, tall }, page) {
  const { x, y, z } = view;
  return { left: x + (page.x + left) * z, top: y + (page.y + top) * z, wide: wide * z, tall: tall * z };
}

function lie(box, { left, top, wide, tall }, more = 0) {
  box.style.display = 'block';
  box.style.left = `${left - more}px`;
  box.style.top = `${top - more}px`;
  box.style.width = `${wide + 2 * more}px`;
  box.style.height = `${tall + 2 * more}px`;
}

function put(box, at, more) {
  if (!at || !at.part.isConnected) {
    box.style.display = 'none';
    return null;
  }
  const on = onScreen(rectOf(at.part), at.page);
  lie(box, on, more);
  return on;
}

function draw() {
  const same = near && chosen && near.part === chosen.part;
  put(byId('near'), same || writing ? null : near, 1);
  const on = put(mark, chosen, chosen && chosen.kind === 'ground' ? 0 : AROUND);
  if (on) {
    const sides = writing ? [] : SIDES[chosen.kind];
    for (const [side, handle] of handles) {
      const isTight = side.length === 1 && ('ns'.includes(side) ? on.wide : on.tall) < SMALL && chosen.kind === 'box';
      handle.hidden = !sides.includes(side) || isTight;
    }
  }
  placePill(on);
  if (writing) cutHole();
}

function drawGuides(guides) {
  for (const name of ['across', 'down']) {
    const box = byId(name), guide = guides && guides[name], { x, y, z } = view;
    if (!guide) {
      box.style.display = 'none';
      continue;
    }
    const { at, from, to } = guide;
    const line = { left: x + from * z, top: y + at * z, wide: (to - from) * z, tall: 0 };
    const upright = { left: x + at * z, top: y + from * z, wide: 0, tall: (to - from) * z };
    lie(box, name === 'across' ? upright : line);
  }
}

function say(words) {
  note.textContent = words;
  note.hidden = !words;
}
say('');
