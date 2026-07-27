import assert from "node:assert/strict";
import test from "node:test";

import {
  findEditorBlobImageReferences,
  hasEditorBlobImageReference,
  readBrowserBlobImagePayload,
  replaceEditorBlobImageReferences,
  sanitizeInlineImageLabel,
} from "../src/document_inline_image_auto_registration.ts";

test("inline image auto registration finds editor blob images without accepting normal assets", () => {
  const markdown = [
    "# 문서",
    "",
    "![첨부 이미지](blob:http://localhost:5173/one)",
    "![이미 등록됨](data:image/png;base64,AA== \"cabinet-asset:asset-1\")",
  ].join("\n");

  const references = findEditorBlobImageReferences(markdown);

  assert.equal(hasEditorBlobImageReference(markdown), true);
  assert.equal(references.length, 1);
  assert.equal(references[0]?.alt, "첨부 이미지");
  assert.equal(references[0]?.blobUrl, "blob:http://localhost:5173/one");
  assert.equal(references[0]?.sourceText, "![첨부 이미지](blob:http://localhost:5173/one)");
});

test("inline image auto registration replaces only completed blob images with Cabinet asset references", () => {
  const markdown = [
    "# 문서",
    "",
    "![첫 이미지](blob:http://localhost:5173/one)",
    "![둘째 이미지](blob:http://localhost:5173/two)",
  ].join("\n");

  const next = replaceEditorBlobImageReferences(markdown, [
    {
      sourceText: "![첫 이미지](blob:http://localhost:5173/one)",
      assetId: "asset-image-1",
      label: "첫 이미지",
    },
  ]);

  assert.equal(next, [
    "# 문서",
    "",
    "![[asset:asset-image-1|첫 이미지]]",
    "![둘째 이미지](blob:http://localhost:5173/two)",
  ].join("\n"));
});

test("inline image payload reads browser blob bytes as bounded attachment input", async () => {
  const reference = findEditorBlobImageReferences("![로고](blob:http://localhost/image)") [0]!;
  const payload = await readBrowserBlobImagePayload(reference, async (url) => {
    assert.equal(url, "blob:http://localhost/image");
    return new Blob([Uint8Array.from([1, 2, 3])], { type: "image/png" });
  });

  assert.equal(payload.reference, reference);
  assert.equal(payload.fileName, "로고.png");
  assert.equal(payload.mediaType, "image/png");
  assert.equal(payload.dataBase64, "AQID");
  assert.equal(payload.byteSize, 3);
});

test("inline image payload rejects unsupported blob media and sanitizes labels", async () => {
  assert.equal(sanitizeInlineImageLabel(" \u0000bad] "), "bad");
  await assert.rejects(
    () => readBrowserBlobImagePayload(
      findEditorBlobImageReferences("![x](blob:http://localhost/text)") [0]!,
      async () => new Blob(["not image"], { type: "text/plain" }),
    ),
    /INLINE_IMAGE_UNSUPPORTED_SOURCE/u,
  );
});
