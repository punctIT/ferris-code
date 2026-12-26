const wheel = { at: 0, isMouse: false };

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
    const by = Math.max(-60, Math.min(60, event.deltaY * unit)), pace = wheel.isMouse ? 0.0035 : 0.01;
    return zoomTo((glide ? glide.z : view.z) * Math.exp(-by * pace), event.clientX, event.clientY);
  }
  const across = event.shiftKey && event.deltaX === 0;
  const [x, y] = across ? [event.deltaY, 0] : [event.deltaX, event.deltaY];
  aim = null;
  moving();
  stand({ x: view.x - x * unit, y: view.y - y * unit, z: view.z });
}

addEventListener('wheel', turn, { passive: false });
