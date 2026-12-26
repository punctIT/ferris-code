const FAR = 80;

function nudge(x, y, event) {
  if (!chosen || chosen.kind === 'ground') return push(-x * FAR, -y * FAR);
  const by = event.shiftKey ? 10 : 1, [left, top] = shiftOf(chosen.part);
  loosen(chosen.part);
  change({ translate: `${Math.round(left) + x * by}px ${Math.round(top) + y * by}px` });
}

const keys = {
  '+': () => zoomBy(1.3),
  '=': () => zoomBy(1.3),
  '-': () => zoomBy(1 / 1.3),
  '0': () => goTo('all'),
  ArrowLeft: event => nudge(-1, 0, event),
  ArrowRight: event => nudge(1, 0, event),
  ArrowUp: event => nudge(0, -1, event),
  ArrowDown: event => nudge(0, 1, event),
  Delete: () => removeChosen(),
  Backspace: () => removeChosen(),
  ']': () => chosen && chosen.kind !== 'ground' && stack(true),
  '[': () => chosen && chosen.kind !== 'ground' && stack(false),
  Enter: () => chosen && canWrite(chosen.part) && write(chosen.page, chosen.part),
  Escape() {
    if (opened) closeMenu();
    else if (picking) closeColours();
    else if (chosen) choose(null);
    else tell(tool === 'Try' ? 'Stopped' : 'Escaped');
  },
  Tab() {},
  ' '() {
    isSpace = true;
    root.dataset.over = 'pan';
  },
};

const withControl = {
  z: event => takeBack(event.shiftKey ? 'Redone' : 'Undone'),
  y: () => takeBack('Redone'),
  d: () => copyChosen(),
};

function takeBack(step) {
  keepNow();
  if (focus) tell(step, focus);
}

addEventListener('keydown', event => {
  const known = event.ctrlKey && withControl[event.key.toLowerCase()] || keys[event.key];
  if (!known) return;
  event.preventDefault();
  if (!hand) known(event);
});
addEventListener('keyup', event => {
  if (event.key === ' ') {
    isSpace = false;
    root.dataset.over = '';
  }
});
addEventListener('blur', () => {
  isSpace = false;
});
