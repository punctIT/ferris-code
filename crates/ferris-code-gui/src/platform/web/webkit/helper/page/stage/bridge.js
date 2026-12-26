addEventListener('message', event => {
  if (event.source !== window || typeof event.data?.toTheApp !== 'string') return;
  event.stopImmediatePropagation();
  webkit.messageHandlers.said.postMessage(event.data.toTheApp);
});
