// The build script prepends the version and the release's precache entries.
const scope = self.registration.scope;
const cachePrefix = `termwork-pwa:${scope}:`;
const cacheName = cachePrefix + version;
const assets = new Map(precache.map(([path, integrity]) => [new URL(path, scope).href, integrity]));
const appShell = new URL("index.html", scope).href;
const assetRoot = new URL("assets/", scope).href;
const currentReleaseClients = new Set();

async function precacheRelease() {
    const cacheExisted = await caches.has(cacheName);
    const cache = await caches.open(cacheName);
    const requests = Array.from(assets, ([url, integrity]) =>
        new Request(url, { cache: "reload", integrity }),
    );

    try {
        await cache.addAll(requests);
    } catch (error) {
        if (!cacheExisted) await caches.delete(cacheName);
        throw error;
    }
}

self.addEventListener("install", event => {
    event.waitUntil((async () => {
        await precacheRelease();
        await self.skipWaiting();
    })());
});

async function pruneOldReleases() {
    const names = await caches.keys();
    const currentIndex = names.indexOf(cacheName);
    if (currentIndex === -1) return;

    // Keep old assets available until every controlled page has loaded this release.
    const windows = await self.clients.matchAll({ type: "window" });
    if (windows.some(client => !currentReleaseClients.has(client.id))) return;

    // CacheStorage lists caches in creation order. Leave newer/in-progress releases alone.
    if (self.registration.installing || self.registration.waiting) return;
    await Promise.all(names.slice(0, currentIndex)
        .filter(name => name.startsWith(cachePrefix))
        .map(name => caches.delete(name)));
}

self.addEventListener("activate", event => {
    event.waitUntil((async () => {
        await self.clients.claim();
        await pruneOldReleases();
    })());
});

self.addEventListener("message", event => {
    if (event.data?.type !== "termwork-page-release" || event.source?.type !== "window") return;

    const client = event.source;
    if (event.data.release === version) {
        currentReleaseClients.add(client.id);
    } else {
        currentReleaseClients.delete(client.id);
    }
    client.postMessage({ type: "termwork-active-release", release: version });
    event.waitUntil(pruneOldReleases());
});

async function cachedOlderAsset(url) {
    const names = await caches.keys();
    for (const name of names.reverse()) {
        if (name.startsWith(cachePrefix) && name !== cacheName) {
            const cached = await caches.match(url, { cacheName: name });
            if (cached) return cached;
        }
    }
}

self.addEventListener("fetch", event => {
    const { request } = event;
    if (request.method !== "GET" || !request.url.startsWith(scope)) return;

    let url = request.url;
    if (!assets.has(url)) {
        if (request.mode === "navigate") {
            url = appShell;
        } else if (url.startsWith(assetRoot)) {
            // Dioxus uses hashed asset URLs, including stylesheets and WASM.
            // An editor on the previous release can finish using its original files.
            event.respondWith((async () => (await cachedOlderAsset(url)) ?? fetch(request))());
            return;
        } else {
            return;
        }
    }

    event.respondWith((async () => {
        const cached = await caches.match(url, { cacheName });
        return cached ?? fetch(request);
    })());
});
