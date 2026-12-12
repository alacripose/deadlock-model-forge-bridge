'use strict';

// The page is an app, in the shape the family landing writer gives one: it declares its
// manifest and keeps its shell offline, and the cache name carries the page build so a device
// holding the previous shell drops it instead of keeping a stale one beside the new one.
// Archive: popit-shell ruling 2026-11-26, service-worker-never-serves-pages-as-scripts.
(function () {
  var link = document.createElement('link');
  link.rel = 'manifest';
  link.href = './manifest.webmanifest';
  document.head.appendChild(link);

  if ('serviceWorker' in navigator) {
    navigator.serviceWorker.register('sw.js').catch(function () {});
  }
})();
