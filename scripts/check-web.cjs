// Check target/web in Chrome under a sub-path, as GitHub Pages serves it: the
// game starts, takes a move, and has the deal back after a reload.
// CHROME names another browser program than the installed Chrome.
const { chromium } = require("playwright-core");
const http = require("node:http");
const fs = require("node:fs");
const path = require("node:path");

const root = path.join(__dirname, "..", "target", "web");
const base = "/solgame/";
const types = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".svg": "image/svg+xml" };

const server = http.createServer((request, response) => {
    const { pathname } = new URL(request.url, "http://localhost");
    let file = path.join(root, pathname.slice(base.length));
    if (pathname.endsWith("/")) file = path.join(file, "index.html");
    if (!pathname.startsWith(base) || !file.startsWith(root) || !fs.existsSync(file)) {
        response.writeHead(404).end();
        return;
    }
    response.writeHead(200, { "Content-Type": types[path.extname(file)] ?? "text/plain" });
    fs.createReadStream(file).pipe(response);
});

async function main() {
    await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
    const browser = await chromium.launch({
        ...(process.env.CHROME ? { executablePath: process.env.CHROME } : { channel: "chrome" }),
        args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
    });
    const problems = [];
    try {
        const page = await browser.newPage({ viewport: { width: 1000, height: 700 } });
        page.on("pageerror", error => problems.push(error.message));
        page.on("response", r => { if (r.status() >= 400) problems.push(`${r.status()} ${r.url()}`); });
        const url = `http://127.0.0.1:${server.address().port}${base}`;
        const started = () => page.waitForFunction(() => started && !broken && document.getElementById("status").hidden);
        // The deal on the table, as the page keeps it for the next visit.
        const kept = () => page.evaluate(() => new Promise((resolve, reject) => {
            const request = database.transaction("files").objectStore("files").get("/data/solgame/table.bin");
            request.onsuccess = () => resolve(request.result?.bytes.length ?? 0);
            request.onerror = () => reject(request.error);
        }));
        const press = async key => { await page.keyboard.press(key, { delay: 100 }); await page.waitForTimeout(500); };

        await page.goto(url);
        await started();
        await page.waitForTimeout(1000);
        await press("Enter");
        await page.waitForTimeout(3000);
        await press("d");
        const before = await kept();
        if (!before) throw new Error("The deal was not kept after a move");
        await page.reload();
        await started();
        await page.waitForTimeout(1000);
        await press("d");
        if (await kept() <= before) throw new Error("The deal did not continue after a reload");
        const licences = await page.request.get(`${url}licenses/`);
        if (!licences.ok()) throw new Error("The licence page is missing");
        if (problems.length) throw new Error(problems.join("\n"));
        console.log("The browser version starts, takes moves and continues after a reload.");
    } finally {
        await browser.close();
        server.close();
    }
}

main().catch(error => { console.error(error); process.exitCode = 1; });
