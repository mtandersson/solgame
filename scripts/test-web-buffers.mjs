// Run with node scripts/test-web-buffers.mjs. Exercise the actual browser
// imports without starting the game or asking for clipboard permissions.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";

const html = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
// Orca uses focus mode for the game area. The status region must remain
// inside that area in fullscreen and outside the canvas fallback content.
assert.match(html, /<div id="stage" role="application" aria-label="Solgame">\s*<canvas [^>]+><\/canvas>\s*<div id="announcement" role="status" aria-live="polite" aria-atomic="true">/);
const start = html.indexOf("const memory = ");
const end = html.indexOf("\n});", start);
assert.ok(start >= 0 && end > start);

const env = {};
const memory = new WebAssembly.Memory({ initial: 1 });
const data = Uint8Array.of(1, 2, 3);
const announcement = {};
const page = {
    TextDecoder,
    document: { getElementById(id) { assert.equal(id, "announcement"); return announcement; } },
    wasm_memory: memory,
    visibleMs() {},
    restart() {},
    miniquad_add_plugin(plugin) { plugin.register_plugin({ env }); },
    saved: [{ path: Uint8Array.of(9), bytes: data, modified: 42 }],
    pasted: data,
    picked: data,
};
runInNewContext(html.slice(start, end + 4), page);

const bytes = new Uint8Array(memory.buffer, 0, 10);
bytes.fill(7);
for (const length of [2, 4]) {
    assert.throws(() => env.solgame_pasted_read(4, length), /buffer length/);
    assert.throws(() => env.solgame_picked_read(4, length), /buffer length/);
    assert.throws(() => env.solgame_saved_read(0, 1, 4, 1, length), /buffer length/);
    assert.throws(() => env.solgame_saved_read(0, 1, 4, length, 3), /buffer length/);
    assert.ok(bytes.every(value => value === 7));
}
assert.equal(env.solgame_saved_read(0, 1, 4, 1, 3), 42);
assert.deepEqual([...bytes], [7, 9, 7, 7, 1, 2, 3, 7, 7, 7]);
env.solgame_picked_read(0, 3);
assert.equal(env.solgame_picked_len(), -1);
env.solgame_pasted_read(7, 3);
assert.deepEqual([...bytes], [1, 2, 3, 7, 1, 2, 3, 1, 2, 3]);
page.pasted = new Uint8Array();
env.solgame_pasted_read(1, 0);

// Persistence must own both the path and the bytes after the Wasm call.
const changes = new Map();
page.change = (path, file) => changes.set(path, file);
const key = new TextEncoder().encode("/data/solgame/å");
new Uint8Array(memory.buffer, 32, key.length).set(key);
bytes.set([4, 5, 6]);
env.solgame_keep(32, key.length, 0, 3, 1234);
bytes.fill(0);
const kept = changes.get("/data/solgame/å");
assert.deepEqual([...kept.bytes], [4, 5, 6]);
assert.equal(kept.modified, 1234);
env.solgame_forget(32, key.length);
assert.equal(changes.get("/data/solgame/å"), null);

// Announcements must be copied out of Wasm as plain UTF-8 before memory changes.
const message = "Åtta <b>♥</b>\u2060";
const encoded = new TextEncoder().encode(message);
new Uint8Array(memory.buffer, 32, encoded.length).set(encoded);
env.solgame_announce(32, encoded.length);
new Uint8Array(memory.buffer).fill(0);
assert.deepEqual(announcement, { textContent: message });

// A fullscreen canvas alone would hide its sibling live region.
const stage = { requestFullscreen() { page.document.fullscreenElement = stage; } };
page.document.getElementById = id => { assert.equal(id, "stage"); return stage; };
page.document.exitFullscreen = () => { page.document.fullscreenElement = null; };
let focused = 0;
page.canvas = { focus() { focused++; } };
await env.sapp_set_fullscreen(true);
assert.equal(env.sapp_is_fullscreen(), true);
assert.equal(env.solgame_fullscreen(), 1);
await env.sapp_set_fullscreen(false);
assert.equal(env.sapp_is_fullscreen(), false);
assert.equal(env.solgame_fullscreen(), 0);
assert.equal(focused, 2);
