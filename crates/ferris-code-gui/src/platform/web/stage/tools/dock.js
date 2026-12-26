const PLACES = {
  bottom: 'Tools on the bottom',
  top: 'Tools on the top',
  left: 'Tools on the left',
  right: 'Tools on the right',
};
const habits = { adjusts: false, side: 'bottom', hidden: false };
const bar = byId('bar'), back = byId('back');

const grip = newButton('Grip', 'Move or hide the tools', event => {
  const { left, top } = event.currentTarget.getBoundingClientRect();
  openMenu(rowsOfTheBar, left, top);
});
grip.className = 'grip';
back.append(newButton('Tools', 'Show the tools', () => arrangeTools({ hidden: false })));

const adjustsRow = () => ({
  icon: 'Adjust', label: 'Auto-adjust', isOn: habits.adjusts, press: () => arrangeTools({ adjusts: !habits.adjusts }),
});

const rowsOfTheBar = () => [
  ...Object.entries(PLACES).map(([side, label]) => ({
    icon: side, label, isOn: !habits.hidden && habits.side === side, press: () => arrangeTools({ side, hidden: false }),
  })),
  habits.hidden
    ? { icon: 'Tools', label: 'Show the tools', press: () => arrangeTools({ hidden: false }) }
    : { icon: 'Hide', label: 'Hide the tools', press: () => arrangeTools({ hidden: true }) },
];

function wearHabits(now) {
  Object.assign(habits, now);
  adjusts = habits.adjusts;
  for (const box of [bar, back]) box.dataset.side = habits.side;
  bar.hidden = habits.hidden;
  back.hidden = !habits.hidden;
  adjusting.classList.toggle('on', adjusts);
  adjusting.dataset.tip = adjusts ? 'Auto-adjust is on: the rest makes room' : 'Auto-adjust is off: the rest stays where it is';
  follow();
}

function arrangeTools(now) {
  wearHabits(now);
  tell({ Arranged: { ...habits } });
}

function nearestSide(x, y) {
  const far = { left: x / innerWidth, right: 1 - x / innerWidth, top: y / innerHeight, bottom: 1 - y / innerHeight };
  return Object.keys(far).reduce((best, side) => far[side] < far[best] ? side : best);
}

const roomOf = side => !habits.hidden && habits.side === side ? BAR : 0;

let carried = null;
grip.addEventListener('pointerdown', event => {
  carried = { x: event.clientX, y: event.clientY, moves: false };
  grip.setPointerCapture(event.pointerId);
});
grip.addEventListener('pointermove', event => {
  if (!carried) return;
  carried.moves ||= Math.hypot(event.clientX - carried.x, event.clientY - carried.y) > 12;
  if (!carried.moves) return;
  const side = nearestSide(event.clientX, event.clientY);
  if (side !== habits.side) arrangeTools({ side });
});
grip.addEventListener('pointerup', () => {
  const { moves } = carried || {};
  carried = null;
  if (moves) grip.addEventListener('click', event => event.stopImmediatePropagation(), { capture: true, once: true });
});
