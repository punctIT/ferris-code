(() => {
  const listeners = [];
  const webview = {
    postMessage: said => postMessage({ toTheApp: JSON.stringify(said) }, '*'),
    addEventListener: (_, listener) => listeners.push(listener),
    hear: data => listeners.forEach(listener => listener({ data })),
  };
  Object.defineProperty(window, 'chrome', { value: Object.freeze({ webview: Object.freeze(webview) }) });
})();
