const PAUSE = 700;
let writing = null;

function insideOf(part) {
  const copy = part.cloneNode(true);
  for (const inner of copy.querySelectorAll('[data-ferris]')) inner.removeAttribute('data-ferris');
  return copy.innerHTML;
}

function putCaret(part, at) {
  const page = part.ownerDocument, words = page.getSelection();
  const spot = at && page.caretRangeFromPoint && page.caretRangeFromPoint(...at);
  if (spot && part.contains(spot.startContainer)) {
    words.removeAllRanges();
    words.addRange(spot);
  } else {
    words.selectAllChildren(part);
  }
}

function write(page, part, x, y) {
  if (writing) stopWriting();
  if (!chosen || chosen.part !== part) choose(page, part);
  const onPage = x === undefined ? null : onBoard(x, y).map((at, side) => at - [page.x, page.y][side]);
  part.setAttribute('contenteditable', 'plaintext-only');
  if (part.contentEditable !== 'plaintext-only') part.setAttribute('contenteditable', 'true');
  const watch = new MutationObserver(() => {
    steady(writing.were);
    settle(page);
    clearTimeout(writing.pause);
    writing.pause = setTimeout(keepWords, PAUSE);
  });
  writing = { page, part, watch, before: insideOf(part), were: standing(part), pause: 0 };
  watch.observe(part, { subtree: true, childList: true, characterData: true });
  page.frame.contentDocument.addEventListener('keydown', whileWriting);
  page.frame.focus();
  part.focus({ preventScroll: true });
  putCaret(part, onPage);
  draw();
}

function cutHole() {
  const { page, part } = writing, { left, top, wide, tall } = rectOf(part);
  const around = `M0 0H${page.wide}V${page.tall}H0Z`;
  page.cover.style.clipPath = `path(evenodd, "${around}M${left - 4} ${top - 4}h${wide + 8}v${tall + 8}h${-wide - 8}Z")`;
}

function keepWords() {
  const { page, part, before } = writing, html = insideOf(part);
  if (html === before) return;
  writing.before = html;
  tell({ Written: { part: numberOf(part), html, looks: takeLooks() } }, page);
}

function stopWriting(keeps = true) {
  if (!writing) return;
  const { page, part, watch, pause } = writing;
  clearTimeout(pause);
  watch.disconnect();
  const isGone = !part.textContent.trim() && !part.querySelector('img, svg') && isPlain(part);
  if (keeps && !isGone) keepWords();
  writing = null;
  page.cover.style.clipPath = '';
  part.removeAttribute('contenteditable');
  const words = part.ownerDocument.getSelection();
  if (words) words.removeAllRanges();
  part.blur();
  page.frame.blur();
  window.focus();
  if (keeps && isGone) return removeChosen();
  if (keeps) tell('Rested', page);
  draw();
}

function whileWriting(event) {
  if (!writing) return;
  event.stopPropagation();
  if (event.key === 'Escape') {
    event.preventDefault();
    stopWriting();
  } else if (event.key === ' ' && writing.part.localName === 'button') {
    event.preventDefault();
    writing.part.ownerDocument.execCommand('insertText', false, ' ');
  }
}
