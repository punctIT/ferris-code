(() => {
  addEventListener('message', event => {
    if (event.source === parent && event.data && event.data.scroll) {
      const [left, top] = event.data.scroll;
      scrollTo({ left, top, behavior: 'instant' });
    }
  });
  addEventListener('scroll', () => parent.postMessage({ scroll: [scrollX, scrollY] }, '*'), { passive: true });
  addEventListener('click', event => {
    const link = event.target.closest && event.target.closest('a[href]');
    const to = link ? link.getAttribute('href') : '#';
    if (to.startsWith('#')) return;
    event.preventDefault();
    const name = to.split(/[?#]/)[0].split('/').pop();
    if (/\.html?$/i.test(name)) parent.postMessage({ go: decodeURI(name) }, '*');
  });
})();
