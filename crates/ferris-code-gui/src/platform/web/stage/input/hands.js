const CLICK = 4, AGAIN = 400, SHORE = 26, TIDE = 14;
let tool = 'Change', hand = null, last = { page: null, at: 0, x: 0, y: 0 }, isSpace = false, tide = 0;

const isTool = event => event.target.closest !== undefined && event.target.closest('.tool') !== null;

const pageAt = event => {
  const body = event.target.closest && event.target.closest('.page');
  return body ? body.page : null;
};

function hold(kind) {
  tool = kind;
  near = null;
  closeMenu();
  if (kind === 'Try') {
    stopWriting();
    choose(null);
  } else {
    stop();
  }
  showTool();
  draw();
}

function pan() {
  const from = { x: view.x, y: view.y };
  return {
    kind: 'pan',
    push(x, y) {
      moving();
      stand({ x: from.x + x, y: from.y + y, z: view.z });
    },
    end() {},
  };
}

function jobOf({ x, y, page, side, isName, isMain }) {
  if (!isMain) return pan();
  if (side && chosen) return sizePart(chosen, side);
  if (isName) return carryPage(page);
  if (!page || tool === 'Try') return pan();
  if (!isEntered(page)) return carryPage(page);
  const part = grabbed(page, x, y);
  if (!part) return isWhole(page) ? carryPage(page) : pan();
  if (!chosen || chosen.part !== part) choose(page, part);
  return adjusts && !isFloating(part) ? sortPart(page, part) : carryPart(page, part);
}

function press(event) {
  if (hand || event.button > 2 || isTool(event)) return;
  event.preventDefault();
  if (document.activeElement !== document.body) document.activeElement.blur();
  stopWriting();
  closeMenu();
  closeColours();
  window.focus();
  const { clientX: x, clientY: y, pointerId: id, button, target } = event, page = pageAt(event);
  hand = {
    id, x, y, page, from: onBoard(x, y), job: null, now: { x, y, isFree: false, isStraight: false },
    side: target.dataset.side,
    isName: page !== null && page.name.contains(target),
    isMain: button === 0 && !isSpace,
    isMenu: button === 2,
  };
  root.setPointerCapture(id);
}

function move(event) {
  const { clientX: x, clientY: y } = event;
  if (!hand) return hover(event, x, y);
  if (event.pointerId !== hand.id) return;
  hand.now = { x, y, isFree: event.ctrlKey || event.altKey, isStraight: event.shiftKey };
  if (!hand.job) {
    if (Math.hypot(x - hand.x, y - hand.y) < CLICK) return;
    aim = null;
    near = null;
    land();
    keepNow();
    hand.job = jobOf(hand);
    root.dataset.does = hand.job.kind;
  }
  pull();
  if (!tide && !hand.job.push) tide = requestAnimationFrame(drift);
}

function pull() {
  const { job, x, y, from, now } = hand;
  if (job.push) return job.push(now.x - x, now.y - y);
  const [left, top] = onBoard(now.x, now.y);
  job.move([left - from[0], top - from[1]], now);
}

function drift() {
  tide = 0;
  if (!hand || !hand.job || hand.job.push) return;
  const { x, y } = hand.now;
  const beyond = (at, room) => at < SHORE ? SHORE - at : at > room - SHORE ? room - SHORE - at : 0;
  const [across, down] = [beyond(x, innerWidth), beyond(y, innerHeight)].map(far => between(far / 2, [-TIDE, TIDE]));
  if (across || down) {
    stand({ x: view.x + across, y: view.y + down, z: view.z });
    pull();
  }
  tide = requestAnimationFrame(drift);
}

function hover(event, x, y) {
  const page = isTool(event) ? null : pageAt(event);
  const canChange = page && tool !== 'Try' && !writing;
  const part = canChange && isEntered(page) && !page.name.contains(event.target) ? partAt(page, x, y) : null;
  near = part && !isGround(page, part) ? { page, part } : null;
  root.dataset.over = isSpace ? 'pan' : near ? 'part' : '';
  draw();
}

function letGo() {
  if (hand) root.releasePointerCapture(hand.id);
  hand = null;
  delete root.dataset.does;
  drawGuides(null);
  say('');
}

function release(event) {
  if (!hand || event.pointerId !== hand.id) return;
  const { job, page, isName, isMain, isMenu, side } = hand;
  letGo();
  if (job) job.end();
  else if (isMenu && event.type === 'pointerup') menuAt(page, event);
  else if (isMain && !side && event.type === 'pointerup') click(page, isName, event);
  draw();
}

function click(page, isName, event) {
  const { clientX: x, clientY: y } = event, now = performance.now();
  const isAgain = last.page === page && now - last.at < AGAIN && Math.hypot(x - last.x, y - last.y) < 8;
  last = { page, at: isAgain ? 0 : now, x, y };
  if (!page) {
    if (tool === 'Try') return;
    choose(null);
    lookAt(null);
    return isAgain && goTo('all');
  }
  if (isName || !isNear(page) || tool === 'Try') {
    choose(null);
    lookAt(page);
    return isAgain && goTo(page.path);
  }
  if (!isEntered(page)) {
    choose(null);
    return lookAt(page);
  }
  const part = partAt(page, x, y), isOnPart = part && !isGround(page, part);
  if (isAgain) {
    if (!isOnPart) return goTo(page.path);
    const reads = parseFloat(lookOf(part).fontSize) * view.z >= READS;
    return canWrite(part) && reads ? write(page, part, x, y) : null;
  }
  const around = event.ctrlKey && chosen && chosen.part.parentElement;
  if (around && around.hasAttribute('data-ferris')) return choose(page, around);
  const wasEmpty = page === focus && !chosen;
  lookAt(page);
  choose(page, isOnPart ? part : wasEmpty ? groundOf(page, part) : null);
}

addEventListener('pointerdown', press);
addEventListener('pointermove', move);
addEventListener('pointerup', release);
addEventListener('pointercancel', release);
addEventListener('resize', follow);
addEventListener('contextmenu', event => event.preventDefault());
addEventListener('mousedown', event => {
  if (!(event.target instanceof HTMLInputElement)) event.preventDefault();
});
root.addEventListener('pointerleave', () => {
  near = null;
  draw();
});
