import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import { createMilkdownDocumentSurfaceAdapter } from "../apps/desktop/src/milkdown_document_surface.ts";
import { createMilkdownTestDomRoot } from "../apps/desktop/tests/support/milkdown_roundtrip_support.ts";

const fixtures = [
  { id: "korean-soft", source: "조합 확인\n한글 입력 보존", lines: 2, soft: true },
  { id: "three-soft", source: "첫 줄\n둘째 줄\n셋째 줄", lines: 3, soft: true },
  { id: "formatted-soft", source: "**첫 줄**\n[둘째 줄](https://example.test)", lines: 2, soft: true },
  { id: "explicit-hard", source: "첫 줄  \n둘째 줄", lines: 2, soft: false },
] as const;

type Evidence = { variant: string; id: string; width: number; lines: number; tops: number[] };

async function mountedMarkup(source: string): Promise<string> {
  const { root, restore } = createMilkdownTestDomRoot();
  root.className = "milkdown-editor-host";
  const changes: string[] = [];
  const adapter = createMilkdownDocumentSurfaceAdapter({
    body: source, revision: 1, readOnly: false,
    onMarkdownChange(body) { changes.push(body); },
  });
  try {
    await adapter.mount(root);
    assert.equal(adapter.lifecycleState, "Ready");
    assert.equal(adapter.currentBody, source);
    assert.ok(adapter.exportMarkdown().includes("\n"), "export must retain the source line break");
    assert.equal(adapter.currentBody, source, "view/export must not rewrite canonical source");
    assert.equal(adapter.currentRevision, 1);
    assert.equal(changes.length, 0, "mount must not publish a document edit");
    return root.outerHTML;
  } finally {
    await adapter.destroy();
    await new Promise(resolve => setTimeout(resolve, 100));
    restore();
  }
}

function browserExecutable(): string {
  const executable = [
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser",
  ].find(existsSync);
  assert.ok(executable, "HEADLESS_CHROMIUM_UNAVAILABLE: line geometry must not skip");
  return executable;
}

function dumpDom(executable: string, url: string, profile: string): Promise<string> {
  return new Promise((resolve, reject) => {
    const child = spawn(executable, [
      "--headless=new", "--disable-gpu", "--disable-background-networking", "--no-first-run",
      `--user-data-dir=${profile}`, "--window-size=1200,1400", "--virtual-time-budget=5000", "--dump-dom", url,
    ], { stdio: ["ignore", "pipe", "ignore"] });
    let output = "";
    let complete = false;
    let settled = false;
    const finish = (failure?: string) => {
      if (settled) return;
      settled = true;
      clearTimeout(timeout);
      if (failure) reject(new Error(failure)); else resolve(output);
    };
    const timeout = setTimeout(() => { child.kill("SIGKILL"); finish("HEADLESS_CHROMIUM_TIMEOUT"); }, 30_000);
    child.stdout.on("data", (chunk: Buffer) => {
      output += chunk.toString("utf8");
      if (output.length > 8 * 1024 * 1024) {
        child.kill("SIGKILL"); finish("HEADLESS_CHROMIUM_OUTPUT_LIMIT");
      } else if (output.trimEnd().endsWith("</html>")) {
        complete = true;
        child.kill("SIGKILL");
      }
    });
    child.on("error", () => finish("HEADLESS_CHROMIUM_START_FAILED"));
    child.on("close", () => finish(complete ? undefined : "HEADLESS_CHROMIUM_DOCUMENT_MISSING"));
  });
}

function separated(evidence: Evidence): boolean {
  return evidence.tops.length === evidence.lines && evidence.tops.every((top, index) => index === 0
    || (top - evidence.tops[index - 1]! >= 12 && top - evidence.tops[index - 1]! <= 36));
}

test("mounted Milkdown source line breaks render on distinct lines without rewriting Markdown", async () => {
  const css = await readFile(new URL("../apps/desktop/dist/styles.css", import.meta.url), "utf8");
  const rendered = [];
  for (const fixture of fixtures) {
    rendered.push({ ...fixture, markup: await mountedMarkup(fixture.source) });
  }
  const cases = ["current", "legacy"].flatMap(variant => [320, 900].flatMap(width => rendered.map(fixture =>
    `<section class="line-fixture ${variant} milkdown-document-surface" data-variant="${variant}" data-id="${fixture.id}" data-lines="${fixture.lines}" data-width="${width}" style="width:${width}px">${fixture.markup}</section>`,
  ))).join("\n");
  const measure = String.raw`
    window.addEventListener("load", () => {
      const results = [...document.querySelectorAll(".line-fixture")].map(fixture => {
        const editor = fixture.querySelector(".ProseMirror");
        const walker = document.createTreeWalker(editor, NodeFilter.SHOW_TEXT);
        const tops = [];
        for (let node = walker.nextNode(); node; node = walker.nextNode()) {
          if (!node.textContent.trim() || node.parentElement.closest('[data-type="hardbreak"]')) continue;
          const range = document.createRange();
          range.selectNodeContents(node);
          tops.push(Math.round(range.getBoundingClientRect().top * 100) / 100);
        }
        return { variant: fixture.dataset.variant, id: fixture.dataset.id, width: +fixture.dataset.width,
          lines: +fixture.dataset.lines, tops };
      });
      document.documentElement.setAttribute("data-line-evidence", encodeURIComponent(JSON.stringify(results)));
    });`;
  const html = `<!doctype html><html><head><meta charset="utf-8"><style>${css}
    body{display:block;margin:0;padding:16px}.line-fixture{margin-bottom:12px}
    .milkdown-editor-host,.milkdown-editor-host .milkdown,.milkdown-editor-host .ProseMirror{min-height:0;font-size:16px;line-height:24px}
    .line-fixture p{margin:0}
    .line-fixture.legacy [data-type="hardbreak"][data-is-inline="true"]::after{content:none!important}
    </style></head><body>${cases}<script>${measure}</script></body></html>`;
  const profile = await mkdtemp(join(tmpdir(), "cabinet-milkdown-lines-chrome-"));
  const server = createServer((_request, response) => {
    response.writeHead(200, { "content-type": "text/html; charset=utf-8" }); response.end(html);
  });
  try {
    await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
    const address = server.address();
    assert.ok(address && typeof address !== "string");
    const stdout = await dumpDom(browserExecutable(), `http://127.0.0.1:${address.port}/`, profile);
    const encoded = stdout.match(/data-line-evidence="([^"]+)"/)?.[1];
    assert.ok(encoded, "LINE_GEOMETRY_EVIDENCE_MISSING");
    const evidence = JSON.parse(decodeURIComponent(encoded)) as Evidence[];
    const current = evidence.filter(item => item.variant === "current");
    assert.equal(current.length, 8);
    assert.deepEqual(current.filter(item => !separated(item)), [], "every physical source line must have a distinct visual line");
    const legacySoft = evidence.filter(item => item.variant === "legacy" && fixtures.some(f => f.id === item.id && f.soft));
    assert.equal(legacySoft.length, 6);
    assert.ok(legacySoft.every(item => !separated(item)), "pre-fix inline-space rendering must fail the same oracle");
  } finally {
    await new Promise<void>(resolve => server.close(() => resolve()));
    await rm(profile, { recursive: true, force: true });
  }
});
