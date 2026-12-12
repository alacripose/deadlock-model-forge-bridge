'use strict';

// The shell cache for the app. A page is never answered with a script: a request whose
// destination is a script only ever gets the script it names.
const SHELL = 'model-forge-bridge-landing-1';
const FILES = ['./', './index.html', './app.js', './forge-gate.js', './rows.json',
               './forge-status.json', './controls.css', './bridge.css',
               './contour.js', './contour.json', './manifest.webmanifest'];

self.addEventListener('install', function (event) {
  event.waitUntil(caches.open(SHELL).then(function (cache) { return cache.addAll(FILES); }));
  self.skipWaiting();
});

self.addEventListener('activate', function (event) {
  event.waitUntil(
    caches.keys().then(function (keys) {
      return Promise.all(keys.filter(function (key) { return key !== SHELL; })
        .map(function (key) { return caches.delete(key); }));
    })
  );
  self.clients.claim();
});

self.addEventListener('fetch', function (event) {
  if (event.request.method !== 'GET') return;
  const url = new URL(event.request.url);
  if (url.origin !== self.location.origin) return;
  if (event.request.destination === 'script' && url.pathname.endsWith('.json')) return;
  event.respondWith(
    caches.match(event.request).then(function (hit) {
      return hit || fetch(event.request).then(function (answer) {
        if (answer.ok && answer.type === 'basic') {
          const copy = answer.clone();
          caches.open(SHELL).then(function (cache) { cache.put(event.request, copy); });
        }
        return answer;
      });
    })
  );
});
