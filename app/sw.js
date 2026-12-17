// The service worker of HTML annotator: once the app has been opened
// online, it opens offline too.
//
// Network first, for every request under the app's own path: online, each
// load is as fresh as without a worker, so a deploy or a rebuild shows at
// once and nothing is ever stuck in a cache. Every good response is kept,
// and offline the kept copy answers. The app's shell (the page, its script,
// its WebAssembly, its stylesheet) is kept on install already: the first
// visit's own requests come before the worker controls the page. It is read
// from the page itself, since trunk names the script and the WebAssembly by
// their hash.
//
// Documents never pass through here: they are read from disk and shown
// through `srcdoc` and `blob:` URLs. Requests to other origins, which only
// a document's own scripts and styles make, pass untouched, and nothing of
// theirs is kept; so do requests outside the app's path on its own origin,
// which on GitHub Pages is shared with every other site of its owner.

const CACHE = "html-annotator-1";

/// Trunk's names for a build's script and WebAssembly: replaced, not
/// updated, by the next build. Their hash is in hex without leading zeros,
/// so one build in sixteen has fewer than sixteen digits.
const BUILT = /-[0-9a-f]{1,16}(_bg)?\.(js|wasm)$/;

self.addEventListener("install", (event) => {
    event.waitUntil(keepShell().then(() => self.skipWaiting()));
});

self.addEventListener("activate", (event) => {
    event.waitUntil(
        caches
            .keys()
            .then((names) =>
                Promise.all(names.filter((name) => name !== CACHE).map((name) => caches.delete(name))),
            )
            .then(() => self.clients.claim()),
    );
});

self.addEventListener("fetch", (event) => {
    const request = event.request;
    if (request.method !== "GET" || !ours(request.url)) {
        return;
    }
    event.respondWith(networkFirst(request));
});

async function networkFirst(request) {
    const cache = await caches.open(CACHE);
    try {
        const response = await fetch(request);
        if (response.ok) {
            await cache.put(request, response.clone());
            if (request.mode === "navigate") {
                await forgetOldBuilds(cache, await response.clone().text());
            }
        }
        return response;
    } catch (offline) {
        const kept =
            (await cache.match(request)) ??
            // Any page of the app is the app's page.
            (request.mode === "navigate" ? await cache.match(self.registration.scope) : undefined);
        if (kept) {
            return kept;
        }
        throw offline;
    }
}

/// Keep the page and every file it loads.
async function keepShell() {
    const cache = await caches.open(CACHE);
    const response = await fetch(self.registration.scope, { cache: "no-cache" });
    if (!response.ok) {
        return;
    }
    await cache.put(self.registration.scope, response.clone());
    const shell = shellOf(await response.text());
    // One by one, so that a file that fails costs only itself.
    await Promise.allSettled(shell.map((url) => cache.add(url)));
}

/// Whether `url` is under the app's own path: the only requests this
/// worker answers, and the only responses it keeps.
function ours(url) {
    return String(url).startsWith(self.registration.scope);
}

/// The files of the app's own path `page` loads: its attributes', and the
/// paths trunk's loader imports. A link elsewhere, such as the author's
/// site, which on GitHub Pages shares the app's origin, is not the app's.
function shellOf(page) {
    const found = new Set();
    for (const match of page.matchAll(/(?:href|src)="([^"#]+)"/g)) {
        found.add(match[1]);
    }
    for (const match of page.matchAll(/['"](\.?\/[^'"\s]+\.(?:js|wasm|css))['"]/g)) {
        found.add(match[1]);
    }
    return [...found]
        .map((url) => new URL(url, self.registration.scope))
        .filter(ours)
        .map(String);
}

/// Drop the script and WebAssembly of builds `page` no longer loads, which
/// would otherwise pile up, one set per deploy.
async function forgetOldBuilds(cache, page) {
    const shell = new Set(shellOf(page));
    for (const request of await cache.keys()) {
        if (BUILT.test(new URL(request.url).pathname) && !shell.has(request.url)) {
            await cache.delete(request);
        }
    }
}
