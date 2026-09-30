import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { Window } from "happy-dom";

import { createPersonalLocalDesktopCapabilityProfile } from "@sponzey-cabinet/client-core";
import { createPersonalWorkspaceHomeModelFromResult } from "@sponzey-cabinet/ui";

import { createDesktopAttachmentsElement } from "../src/react_exploration_surfaces.ts";

const widths = [275, 600] as const;
const media = ["portrait", "landscape", "square", "text"] as const;
type Media = typeof media[number];

const model = createPersonalWorkspaceHomeModelFromResult(
  createPersonalLocalDesktopCapabilityProfile(),
  {
    workspaceId: "workspace-geometry",
    state: "Ready",
    healthStatus: "Healthy",
    backupStatus: "Fresh",
    recentDocuments: [],
    favorites: [],
    tags: [],
    recentChanges: [],
    unfinishedItems: [],
  },
);

const callbacks = {
  onAssetSelect() {},
  onAssetRetry() {},
  onAssetImport() {},
  onAssetWorkspace() {},
  onAssetLink() {},
  onAssetUnlink() {},
  onAssetCancel() {},
  onAssetPreview() {},
  onAssetPreviewClose() {},
} as unknown as Parameters<typeof createDesktopAttachmentsElement>[2];

function imageUrl(kind: Exclude<Media, "text">): string {
  const dimensions = kind === "portrait" ? [400, 1600] : kind === "landscape" ? [1600, 400] : [1000, 1000];
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${dimensions[0]}" height="${dimensions[1]}" viewBox="0 0 ${dimensions[0]} ${dimensions[1]}"><rect width="100%" height="100%" fill="#245b62"/></svg>`;
  return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
}

function inspectorMarkup(kind: Media): string {
  const isText = kind === "text";
  const fileName = isText ? `${"긴파일이름".repeat(50)}.txt` : `${kind}.svg`;
  const markup = renderToStaticMarkup(createDesktopAttachmentsElement(model, {
    state: "Ready",
    scope: "Document",
    workspaceId: "workspace-geometry",
    documentId: "document-geometry",
    generation: 1,
    selectedAssetId: "asset-geometry",
    previewState: "Ready",
    page: {
      queryName: "list-document-assets",
      workspaceId: "workspace-geometry",
      documentId: "document-geometry",
      assets: [{ assetId: "asset-geometry", label: "Fixture", fileName, mediaType: isText ? "text/plain" : "image/svg+xml", byteSize: 100, status: "available" }],
    },
    detail: {
      assetId: "asset-geometry", fileName, mediaType: isText ? "text/plain" : "image/svg+xml", byteSize: 100,
      version: 1, previewCapability: isText ? "text" : "image", extractionStatus: "not_requested",
      referenceCount: 1, linkedDocumentIds: ["document-geometry"], linkedDocuments: [],
    },
    preview: {
      assetId: "asset-geometry", capability: isText ? "text" : "image", mediaType: isText ? "text/plain" : "image/svg+xml",
      presentation: isText ? "text" : "data_url",
      content: isText ? `${"한글 긴 미리보기 내용 ".repeat(500)}` : imageUrl(kind),
    },
  }, callbacks));
  const window = new Window();
  try {
    window.document.body.innerHTML = markup;
    const inspector = window.document.querySelector(".asset-inspector");
    assert.ok(inspector, "React attachment surface must render its inspector");
    return inspector.outerHTML;
  } finally {
    void window.happyDOM.close();
  }
}

function browserExecutable(): string {
  const candidates = [
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/usr/bin/google-chrome",
    "/usr/bin/chromium",
    "/usr/bin/chromium-browser",
  ];
  const found = candidates.find((candidate) => existsSync(candidate));
  assert.ok(found, "HEADLESS_CHROMIUM_UNAVAILABLE: geometry verification must not skip");
  return found;
}

function fixtureHtml(css: string): string {
  const cases = ["current", "legacy"].flatMap((variant) => widths.flatMap((width) => media.map((kind) =>
    `<div class="fixture ${variant}" data-case="${variant}-${width}-${kind}" data-width="${width}" data-kind="${kind}" style="width:${width}px;height:500px;display:grid;grid-template-columns:minmax(0,1fr);overflow:hidden">${inspectorMarkup(kind)}</div>`,
  ))).join("\n");
  // A deliberate pre-containment mutation proves that the geometry oracle rejects intrinsic-media overlap.
  const legacyCss = `.fixture.legacy .asset-preview{display:block;overflow:visible}.fixture.legacy .asset-preview img{width:auto;height:auto;max-width:none;max-height:none;object-fit:fill}.fixture.legacy .asset-preview pre{width:max-content;height:auto;overflow:visible}`;
  const responsiveLayout = `<div class="assets-layout responsive-layout" data-responsive-layout style="width:760px;height:400px"><div class="asset-library" style="height:180px"></div>${inspectorMarkup("portrait")}</div>`;
  const measure = String.raw`
    window.addEventListener("load", async () => {
      await Promise.all([...document.querySelectorAll("img")].map((img) => img.decode().catch(() => {})));
      const round = (value) => Math.round(value * 100) / 100;
      const results = [...document.querySelectorAll(".fixture")].map((fixture) => {
        const inspector = fixture.querySelector(".asset-inspector");
        const frame = inspector.querySelector(".asset-preview");
        const content = frame.querySelector("img, pre");
        const heading = inspector.querySelector("h2");
        const action = inspector.querySelector('[data-action="refresh-asset-preview"]');
        const frameBox = frame.getBoundingClientRect();
        const contentBox = content.getBoundingClientRect();
        const headingBox = heading.getBoundingClientRect();
        const inspectorBox = inspector.getBoundingClientRect();
        action.scrollIntoView({ block: "center", inline: "nearest" });
        const actionBox = action.getBoundingClientRect();
        const hit = document.elementFromPoint(actionBox.left + actionBox.width / 2, actionBox.top + actionBox.height / 2);
        const image = content.tagName === "IMG" ? content : null;
        return {
          case: fixture.dataset.case,
          width: Number(fixture.dataset.width),
          kind: fixture.dataset.kind,
          decoded: image ? image.complete && image.naturalWidth > 0 && image.naturalHeight > 0 : true,
          naturalRatio: image ? round(image.naturalWidth / image.naturalHeight) : null,
          objectFit: image ? getComputedStyle(image).objectFit : null,
          frameWidth: round(frameBox.width),
          frameHeight: round(frameBox.height),
          contentInside: contentBox.left >= frameBox.left - 1 && contentBox.top >= frameBox.top - 1 && contentBox.right <= frameBox.right + 1 && contentBox.bottom <= frameBox.bottom + 1,
          headingClear: contentBox.bottom <= headingBox.top + 1 && frameBox.bottom <= headingBox.top + 1,
          inspectorInside: inspectorBox.width <= Number(fixture.dataset.width) + 1 && inspector.scrollWidth <= inspector.clientWidth + 1,
          textScroll: image ? null : content.scrollHeight > content.clientHeight && getComputedStyle(content).overflowY === "auto",
          actionHit: hit === action || action.contains(hit),
        };
      });
      document.body.dataset.evidence = encodeURIComponent(JSON.stringify(results));
      const layout = document.querySelector("[data-responsive-layout]");
      const inspector = layout.querySelector(".asset-inspector");
      const frame = inspector.querySelector(".asset-preview");
      const image = frame.querySelector("img");
      const heading = inspector.querySelector("h2");
      const action = inspector.querySelector('[data-action="refresh-asset-preview"]');
      frame.scrollIntoView({ block: "start", inline: "nearest" });
      const viewport = { left: 0, top: 0, right: document.documentElement.clientWidth, bottom: document.documentElement.clientHeight };
      const frameBox = frame.getBoundingClientRect();
      const imageBox = image.getBoundingClientRect();
      const headingBox = heading.getBoundingClientRect();
      const inspectorBox = inspector.getBoundingClientRect();
      const contains = (inner, outer) => inner.left >= outer.left - 1 && inner.top >= outer.top - 1 && inner.right <= outer.right + 1 && inner.bottom <= outer.bottom + 1;
      const previewVisible = contains(frameBox, viewport) && contains(headingBox, viewport);
      const geometry = {
        inspectorMinHeight: inspectorBox.height >= 240,
        frameContained: contains(frameBox, inspectorBox),
        imageContained: contains(imageBox, frameBox),
        previewVisible,
        actionHit: false,
      };
      action.scrollIntoView({ block: "center", inline: "nearest" });
      const actionBox = action.getBoundingClientRect();
      const hit = document.elementFromPoint(actionBox.left + actionBox.width / 2, actionBox.top + actionBox.height / 2);
      geometry.actionHit = hit === action || action.contains(hit);
      document.body.dataset.responsiveEvidence = encodeURIComponent(JSON.stringify(geometry));
    });`;
  return `<!doctype html><html><head><meta charset="utf-8"><style>${css}\n${legacyCss}</style></head><body>${cases}${responsiveLayout}<script>${measure}</script></body></html>`;
}

type Evidence = {
  case: string;
  width: number;
  kind: Media;
  decoded: boolean;
  naturalRatio: number | null;
  objectFit: string | null;
  frameWidth: number;
  frameHeight: number;
  contentInside: boolean;
  headingClear: boolean;
  inspectorInside: boolean;
  textScroll: boolean | null;
  actionHit: boolean;
};

function dumpChromeDom(executable: string, url: string, profile: string): Promise<string> {
  return new Promise((resolve, reject) => {
    const child = spawn(executable, [
      "--headless=new", "--disable-gpu", "--disable-background-networking", "--no-first-run",
      `--user-data-dir=${profile}`, "--window-size=760,640", "--virtual-time-budget=5000", "--dump-dom", url,
    ], { stdio: ["ignore", "pipe", "ignore"] });
    let output = "";
    let documentComplete = false;
    let settled = false;
    const finish = (failure?: string) => {
      if (settled) return;
      settled = true;
      clearTimeout(timeout);
      if (failure) reject(new Error(failure));
      else resolve(output);
    };
    const timeout = setTimeout(() => {
      child.kill("SIGKILL");
      finish("HEADLESS_CHROMIUM_TIMEOUT");
    }, 30_000);
    child.stdout.on("data", (chunk: Buffer) => {
      output += chunk.toString("utf8");
      if (output.length > 8 * 1024 * 1024) {
        child.kill("SIGKILL");
        finish("HEADLESS_CHROMIUM_OUTPUT_LIMIT");
      } else if (output.trimEnd().endsWith("</html>")) {
        documentComplete = true;
        // Chrome can keep background helpers alive after --dump-dom; terminate only this fixture process.
        child.kill("SIGKILL");
      }
    });
    child.on("error", () => finish("HEADLESS_CHROMIUM_START_FAILED"));
    child.on("close", () => finish(documentComplete ? undefined : "HEADLESS_CHROMIUM_DOCUMENT_MISSING"));
  });
}

function passes(result: Evidence): boolean {
  const expectedRatio = result.kind === "portrait" ? 0.25 : result.kind === "landscape" ? 4 : result.kind === "square" ? 1 : null;
  return result.decoded && result.frameWidth >= result.width - 40 && result.frameWidth <= result.width + 1
    && result.frameHeight >= 119 && result.frameHeight <= 122
    && result.contentInside && result.headingClear && result.inspectorInside && result.actionHit
    && (result.kind === "text" ? result.textScroll === true : result.objectFit === "contain" && result.naturalRatio === expectedRatio);
}

test("built desktop CSS contains real attachment inspector media without obscuring metadata or actions", async () => {
  const css = await readFile(new URL("../dist/styles.css", import.meta.url), "utf8");
  assert.match(css, /\.asset-preview img\s*\{/);
  const html = fixtureHtml(css);
  const profile = await mkdtemp(join(tmpdir(), "cabinet-inspector-chrome-"));
  const server = createServer((_request, response) => {
    response.writeHead(200, { "content-type": "text/html; charset=utf-8" });
    response.end(html);
  });
  try {
    await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
    const address = server.address();
    assert.ok(address && typeof address !== "string");
    const stdout = await dumpChromeDom(browserExecutable(), `http://127.0.0.1:${address.port}/`, profile);
    const encoded = stdout.match(/data-evidence="([^"]+)"/)?.[1];
    assert.ok(encoded, "HEADLESS_GEOMETRY_EVIDENCE_MISSING");
    const results = JSON.parse(decodeURIComponent(encoded)) as Evidence[];
    const current = results.filter((result) => result.case.startsWith("current-"));
    const legacy = results.filter((result) => result.case.startsWith("legacy-"));
    assert.equal(current.length, 8);
    assert.equal(legacy.length, 8);
    assert.deepEqual(current.filter((result) => !passes(result)), [], "current inspector must pass every browser geometry case");
    assert.ok(legacy.some((result) => result.kind === "portrait" && !passes(result)), "legacy portrait overflow must fail the same oracle");
    assert.ok(legacy.some((result) => result.kind === "text" && !passes(result)), "legacy long text overflow must fail the same oracle");
    const responsiveEncoded = stdout.match(/data-responsive-evidence="([^"]+)"/)?.[1];
    assert.ok(responsiveEncoded, "RESPONSIVE_LAYOUT_EVIDENCE_MISSING");
    assert.deepEqual(JSON.parse(decodeURIComponent(responsiveEncoded)), {
      inspectorMinHeight: true,
      frameContained: true,
      imageContained: true,
      previewVisible: true,
      actionHit: true,
    }, "stacked inspector must keep preview geometry visible and the action reachable at a narrow viewport");
  } finally {
    await new Promise<void>((resolve) => server.close(() => resolve()));
    await rm(profile, { recursive: true, force: true });
  }
});
