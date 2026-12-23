const CLICK = 4, AGAIN = 400;
let tool = 'Look', hand = null, last = { page: null, at: 0 }, wheel = { at: 0, isMouse: false };

const pageAt = event => {
  const body = event.target.closest && event.target.closest('.page');
  return body ? body.page : null;
};

function hold(kind) {
  tool = kind;
  near = null;
  if (kind !== 'Change') take(null);
  if (kind !== 'Try') stop();
  draw();
}

function press(event) {
  if (event.button > 1 || hand) return;
  event.preventDefault();
  window.focus();
  const page = pageAt(event), byName = page !== null && event.target === page.name && event.button === 0;
  hand = { id: event.pointerId, x: event.clientX, y: event.clientY, view: { ...view }, page, byName, goes: false, isMain: event.button === 0 };
  root.setPointerCapture(event.pointerId);
}

function move(event) {
  if (!hand) {
    if (tool !== 'Change') return;
    const page = pageAt(event), part = partAt(page, event.clientX, event.clientY);
    near = part ? { page, part } : null;
    return draw();
  }
  if (event.pointerId !== hand.id) return;
  const x = event.clientX - hand.x, y = event.clientY - hand.y;
  if (!hand.goes) {
    if (Math.hypot(x, y) < CLICK) return;
    hand.goes = true;
    aim = null;
    near = null;
    root.classList.add('dragging');
    if (hand.byName) {
      fixAll();
      hand.at = hand.page.at;
    }
  }
  if (hand.byName) {
    const { page, at } = hand;
    page.at = [Math.round(at[0] + x / view.z), Math.round(at[1] + y / view.z)];
    [page.x, page.y] = page.at;
    lay(page);
    return draw();
  }
  moving();
  stand({ x: hand.view.x + x, y: hand.view.y + y, z: view.z });
}

function release(event) {
  if (!hand || event.pointerId !== hand.id) return;
  const { page, byName, goes, isMain } = hand;
  hand = null;
  root.classList.remove('dragging');
  if (goes) {
    if (byName) tell({ Moved: page.at }, page.path);
  } else if (isMain && event.type === 'pointerup') {
    click(page, byName, event.clientX, event.clientY);
  }
}

function click(page, byName, x, y) {
  if (tool === 'Change' && !byName) return choose(page, partAt(page, x, y));
  const now = performance.now(), again = last.page === page && now - last.at < AGAIN;
  last = { page, at: again ? 0 : now };
  if (again) goTo(page ? page.path : 'all');
  if (page === focus || (!page && tool === 'Try')) return;
  setFocus(page);
  tell('Focused', page ? page.path : null);
}

function turn(event) {
  event.preventDefault();
  if (hand) return;
  const now = performance.now();
  if (now - wheel.at > 250) {
    wheel.isMouse = event.deltaMode !== 0 || (event.deltaX === 0 && event.wheelDeltaY % 120 === 0);
  }
  wheel.at = now;
  const unit = event.deltaMode === 0 ? 1 : 33;
  if (event.ctrlKey || (wheel.isMouse && !event.shiftKey)) {
    const by = Math.max(-60, Math.min(60, event.deltaY * unit));
    const pace = wheel.isMouse ? 0.0035 : 0.01;
    return zoomAt(view.z * Math.exp(-by * pace), event.clientX, event.clientY);
  }
  const across = event.shiftKey && event.deltaX === 0;
  const [x, y] = across ? [event.deltaY, 0] : [event.deltaX, event.deltaY];
  aim = null;
  moving();
  stand({ x: view.x - x * unit, y: view.y - y * unit, z: view.z });
}

const keys = {
  '+': () => zoom('In'),
  '=': () => zoom('In'),
  '-': () => zoom('Out'),
  '0': () => zoom('All'),
  ArrowLeft: () => push(80, 0),
  ArrowRight: () => push(-80, 0),
  ArrowUp: () => push(0, 80),
  ArrowDown: () => push(0, -80),
  Escape() {
    if (chosen) choose(null);
    else tell(tool === 'Try' ? 'Stopped' : 'Escaped');
  },
  Tab() {},
};

function push(x, y) {
  aim = null;
  fly({ x: view.x + x, y: view.y + y, z: view.z });
}

function zoom(kind) {
  if (kind === 'All') return goTo('all');
  const z = within(view.z * (kind === 'In' ? 1.3 : 1 / 1.3)), by = z / view.z;
  const [x, y] = [innerWidth / 2, innerHeight / 2];
  aim = null;
  fly({ x: x - (x - view.x) * by, y: y - (y - view.y) * by, z });
}

addEventListener('pointerdown', press);
addEventListener('pointermove', move);
addEventListener('pointerup', release);
addEventListener('pointercancel', release);
addEventListener('wheel', turn, { passive: false });
addEventListener('resize', follow);
addEventListener('mousedown', event => event.preventDefault());
root.addEventListener('pointerleave', () => { near = null; draw(); });
addEventListener('keydown', event => {
  if (!keys[event.key]) return;
  event.preventDefault();
  keys[event.key]();
});
