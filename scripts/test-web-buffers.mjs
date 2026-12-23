// Run with node scripts/test-web-buffers.mjs. Exercise the actual browser
// imports without starting the game or asking for clipboard permissions.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";

const html = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const start = html.indexOf("const memory = ");
const end = html.indexOf("\n});", start);
assert.ok(start >= 0 && end > start);

const env = {};
const memory = new WebAssembly.Memory({ initial: 1 });
const data = Uint8Array.of(1, 2, 3);
const page = {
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
