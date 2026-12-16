// The build script prepends the version and the release's precache entries.
const scope = self.registration.scope;
const cachePrefix = `termwork-pwa:${scope}:`;
const cacheName = cachePrefix + version;
const assets = new Map(precache.map(([path, integrity]) => [new URL(path, scope).href, integrity]));
const appShell = new URL("index.html", scope).href;

async function precacheRelease() {
    const cache = await caches.open(cacheName);
    const requests = Array.from(assets, ([url, integrity]) =>
        new Request(url, { cache: "reload", integrity }),
    );

    try {
        await cache.addAll(requests);
    } catch (error) {
        await caches.delete(cacheName);
        throw error;
    }
}

self.addEventListener("install", event => {
    event.waitUntil(precacheRelease());
});

// Keep open tabs on their current release until the browser activates the update.
self.addEventListener("activate", event => {
    event.waitUntil((async () => {
        const names = await caches.keys();
        await Promise.all(names
            .filter(name => name.startsWith(cachePrefix) && name !== cacheName)
            .map(name => caches.delete(name)));
    })());
});

self.addEventListener("fetch", event => {
    const { request } = event;
    if (request.method !== "GET" || !request.url.startsWith(scope)) return;

    let url = request.url;
    if (!assets.has(url)) {
        if (request.mode !== "navigate") return;
        url = appShell;
    }

    event.respondWith((async () => {
        const cached = await caches.match(url, { cacheName });
        return cached ?? fetch(request);
    })());
});
