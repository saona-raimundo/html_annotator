#!/usr/bin/env python3
"""The service worker, in a real browser.

Once the app has been opened online, it opens offline. And a new build
replaces the old one in what the worker keeps, rather than piling up beside
it, one script and WebAssembly module per deploy.

Usage: python3 tests/offline.py DIST, with GECKODRIVER or CHROMEDRIVER
naming the driver, as for the wasm-bindgen tests. DIST is a release build;
`just offline` makes one and runs this. Nothing but Python's standard
library: the browser is driven over WebDriver's HTTP protocol, and the app
is served from here with `Cache-Control: no-cache`, so that every visit sees
the build being served, as a visit after a deploy does once HTTP caches let
go of the old page. It is served under a path of its own, as on GitHub
Pages, where other sites share its origin.
"""

import functools
import http.server
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time
import traceback
import urllib.error
import urllib.request
from pathlib import Path


def free_port():
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


class Fresh(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()

    def log_message(self, *args):
        pass


class Server:
    """`directory` served at `port` until stopped."""

    def __init__(self, directory, port):
        handler = functools.partial(Fresh, directory=str(directory))
        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", port), handler)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def stop(self):
        self.server.shutdown()
        self.server.server_close()


class Browser:
    """A headless browser, through its WebDriver."""

    def __init__(self):
        if os.environ.get("GECKODRIVER"):
            driver = os.environ["GECKODRIVER"]
            capabilities = {"moz:firefoxOptions": {"args": ["-headless"]}}
        elif os.environ.get("CHROMEDRIVER"):
            driver = os.environ["CHROMEDRIVER"]
            capabilities = {"goog:chromeOptions": {"args": ["--headless=new"]}}
        else:
            sys.exit("Set GECKODRIVER or CHROMEDRIVER to the driver to use.")
        port = free_port()
        self.address = f"http://127.0.0.1:{port}"
        self.process = subprocess.Popen(
            [driver, f"--port={port}"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL
        )
        for _ in range(100):
            try:
                if self.call("GET", "/status").get("ready"):
                    break
            except OSError:
                pass
            time.sleep(0.1)
        session = self.call("POST", "/session", {"capabilities": {"alwaysMatch": capabilities}})
        self.session = f"/session/{session['sessionId']}"

    def call(self, method, path, body=None):
        data = None if body is None else json.dumps(body).encode()
        request = urllib.request.Request(
            self.address + path,
            data=data,
            method=method,
            headers={"Content-Type": "application/json"},
        )
        try:
            with urllib.request.urlopen(request, timeout=120) as response:
                return json.load(response)["value"]
        except urllib.error.HTTPError as error:
            raise Failure(json.load(error)["value"].get("message", str(error))) from None

    def go(self, url):
        self.call("POST", f"{self.session}/url", {"url": url})

    def run(self, script):
        """The value an asynchronous `script` passes to its last argument."""
        return self.call("POST", f"{self.session}/execute/async", {"script": script, "args": []})

    def close(self):
        try:
            self.call("DELETE", self.session)
        finally:
            self.process.terminate()


class Failure(Exception):
    pass


def expect(condition, what):
    if not condition:
        raise Failure(what)
    print(f"ok: {what}")


# What the worker keeps, once it controls the page and has kept the shell.
KEPT = """
const done = arguments[arguments.length - 1];
navigator.serviceWorker.ready
    .then(() => new Promise((resolve) => setTimeout(resolve, 1500)))
    .then(() => caches.open('html-annotator-1'))
    .then((cache) => cache.keys())
    .then((keys) => done({
        controlled: !!navigator.serviceWorker.controller,
        kept: keys.map((request) => new URL(request.url).pathname),
    }))
    .catch((error) => done({error: String(error)}));
"""

# Whether the app started: its WebAssembly ran and drew the welcome.
STARTED = """
const done = arguments[arguments.length - 1];
const started = () =>
    typeof window.wasmBindings === 'object' && !!document.querySelector('.welcome h2');
let tries = 0;
(function wait() {
    if (started() || ++tries > 100) {
        done(started());
    } else {
        setTimeout(wait, 100);
    }
})();
"""


def built(dist):
    """The names of a build's script and WebAssembly. Each has a hash of its
    own since trunk 0.22, where 0.21 gave both the script's."""
    script = next(dist.glob("html_annotator_app-*.js")).name
    module = next(dist.glob("html_annotator_app-*_bg.wasm")).name
    return script, module


def rebuilt(dist, into, new):
    """`dist` as another build would be: the same files, but the script and
    WebAssembly named by the hash `new`, as trunk names them by theirs."""
    shutil.copytree(dist, into, dirs_exist_ok=True)
    page = into / "index.html"
    text = page.read_text()
    for name in built(into):
        renamed = re.sub(r"^html_annotator_app-[0-9a-f]+", f"html_annotator_app-{new}", name)
        (into / name).rename(into / renamed)
        text = text.replace(name, renamed)
    page.write_text(text)
    return into


def linking_outside(dist):
    """`dist`, its page linking to the root of its origin too, as the app's
    page links to its author's site, which GitHub Pages serves from the same
    origin."""
    page = dist / "index.html"
    text = page.read_text()
    if "</head>" not in text:
        raise Failure("the page has no </head> to add a link before")
    page.write_text(text.replace("</head>", '<link rel="author" href="/"></head>', 1))
    return dist


# Where the app is served: under a path of its own, as GitHub Pages serves a
# project's site, on an origin it shares with other sites.
PATH = "/html_annotator/"


def main():
    source = Path(sys.argv[1]).resolve()
    port = free_port()
    app = f"http://127.0.0.1:{port}{PATH}"
    browser = None
    first = tempfile.TemporaryDirectory()
    try:
        browser = Browser()
        # Trunk writes a build's hash in hex with no leading zeros, so one
        # in sixteen has fewer than sixteen digits: the build served first
        # here has fifteen, and the deploy must still forget it.
        dist = rebuilt(source, Path(first.name) / PATH.strip("/"), "123456789abcdef")
        linking_outside(dist)
        script, module = built(dist)
        server = Server(first.name, port)
        browser.go(app)
        found = browser.run(KEPT)
        kept = set(found.get("kept", []))
        expect(found.get("controlled"), "the worker controls the page once it is installed")
        expect(
            {PATH, f"{PATH}assets/style.css", f"{PATH}{script}", f"{PATH}{module}"} <= kept,
            f"it keeps the page, its stylesheet, {script} and {module}",
        )
        expect(
            all(path.startswith(PATH) for path in kept),
            "and nothing outside its own path, such as the root its page links to",
        )
        server.stop()
        try:
            urllib.request.urlopen(app, timeout=3)
            raise Failure("the server still answers")
        except urllib.error.URLError:
            pass
        browser.go(app)
        expect(browser.run(STARTED), "with the server gone, the app starts from what was kept")

        with tempfile.TemporaryDirectory() as other:
            next_build = rebuilt(dist, Path(other) / PATH.strip("/"), "0123456789abcdef")
            server = Server(other, port)
            browser.go(app)
            kept = set(browser.run(KEPT).get("kept", []))
            new_script, new_module = built(next_build)
            expect(
                {f"{PATH}{new_script}", f"{PATH}{new_module}"} <= kept,
                "after a deploy, it keeps the new build's script and WebAssembly",
            )
            expect(
                not {f"{PATH}{script}", f"{PATH}{module}"} & kept,
                "and forgets the old build's",
            )
            server.stop()
    except Exception as error:
        if isinstance(error, Failure):
            message = str(error)
        else:
            traceback.print_exc()
            message = f"{type(error).__name__}: {error}"
        print(f"FAILED: {message}")
        if os.environ.get("GITHUB_ACTIONS") == "true":
            # An annotation, which the run's summary shows without its log.
            browser_name = "Firefox" if os.environ.get("GECKODRIVER") else "Chrome"
            escaped = message.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")
            print(f"::error title=offline.py in {browser_name}::{escaped}")
        sys.exit(1)
    finally:
        if browser is not None:
            browser.close()
        first.cleanup()


if __name__ == "__main__":
    main()
