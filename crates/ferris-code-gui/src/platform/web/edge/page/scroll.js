((down) => {
  const known = window[Symbol.for("ferris-code")];
  if (down && known?.next?.isConnected) {
    known.next.scrollIntoView({ block: "start", behavior: "instant" });
    return {};
  }
  const canScroll = (el) => {
    const style = getComputedStyle(el);
    return el.scrollHeight > el.clientHeight + 4 && /auto|scroll/.test(style.overflowY);
  };
  let place = document.elementFromPoint(innerWidth / 2, innerHeight / 2);
  while (place && !canScroll(place)) place = place.parentElement;
  const page = place ?? document.scrollingElement;
  const height = place ? place.clientHeight : innerHeight;
  page?.scrollBy({ top: (down ? 0.9 : -0.9) * height, behavior: "instant" });
  return {};
})
