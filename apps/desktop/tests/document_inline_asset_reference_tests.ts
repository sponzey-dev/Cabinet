import assert from "node:assert/strict";
import test from "node:test";

import {
  appendCompletedImageAssetReferences,
  repairUnattachedImageFallbackReferences,
} from "../src/document_inline_asset_reference.ts";

test("inline asset reference appends completed imported images without storing bytes in Markdown", () => {
  const body = "# 문서";
  const next = appendCompletedImageAssetReferences(
    body,
    [
      { assetId: "image-1", label: "화면.png", fileName: "화면.png", mediaType: "image/png" },
      { assetId: "pdf-1", label: "설계.pdf", fileName: "설계.pdf", mediaType: "application/pdf" },
    ],
    [
      { stage: "Completed", assetId: "image-1", displayName: "화면.png" },
      { stage: "Completed", assetId: "pdf-1", displayName: "설계.pdf" },
    ],
  );

  assert.equal(next, "# 문서\n\n![[asset:image-1|화면.png]]");
  assert.doesNotMatch(next, /data:image|blob:|base64/u);
});

test("inline asset reference removes empty editor upload placeholders when appending completed images", () => {
  const body = ["# 문서", "", "![]()", "", "[[Cabinet]]"].join("\n");
  const next = appendCompletedImageAssetReferences(
    body,
    [{ assetId: "image-1", label: "화면.png", fileName: "화면.png", mediaType: "image/png" }],
    [{ stage: "Completed", assetId: "image-1", displayName: "화면.png" }],
  );

  assert.equal(next, ["# 문서", "", "[[Cabinet]]", "", "![[asset:image-1|화면.png]]"].join("\n"));
  assert.doesNotMatch(next, /!\[\]\(\)|Upload file|paste link|data:image|blob:|base64/u);
});

test("inline asset reference does not duplicate existing image references", () => {
  const body = "# 문서\n\n![[asset:image-1|화면.png]]";
  const next = appendCompletedImageAssetReferences(
    body,
    [{ assetId: "image-1", label: "화면.png", fileName: "화면.png", mediaType: "image/png" }],
    [{ stage: "Completed", assetId: "image-1", displayName: "화면.png" }],
  );

  assert.equal(next, body);
});

test("inline asset reference ignores unfinished operations and unsafe labels", () => {
  const next = appendCompletedImageAssetReferences(
    "",
    [{ assetId: "image-1", label: "나쁜]이름.png", fileName: "ignored.png", mediaType: "image/png" }],
    [
      { stage: "Importing", assetId: "image-1", displayName: "나쁜]이름.png" },
      { stage: "Completed", assetId: "image-1", displayName: "나쁜]이름.png" },
    ],
  );

  assert.equal(next, "![[asset:image-1|나쁜이름.png]]");
});

test("inline asset reference repairs saved Milkdown upload fallback from linked image assets", () => {
  const body = [
    "# 두번째 문서",
    "",
    "[[Cabinet]]",
    "",
    "> 1.00 파일은 아직 문서 첨부로 저장되지 않았습니다. 오른쪽 첨부 파일에서 다시 추가하세요.",
    "",
    "[[그저 그런 문서]]",
  ].join("\n");
  const next = repairUnattachedImageFallbackReferences(
    body,
    [
      { assetId: "image-1", label: "1.00", fileName: "1.00.png", mediaType: "image/png" },
      { assetId: "image-2", label: "retry", fileName: "retry.png", mediaType: "image/png" },
      { assetId: "pdf-1", label: "spec", fileName: "spec.pdf", mediaType: "application/pdf" },
    ],
  );

  assert.equal(next, [
    "# 두번째 문서",
    "",
    "[[Cabinet]]",
    "",
    "[[그저 그런 문서]]",
    "",
    "![[asset:image-1|1.00]]",
    "",
    "![[asset:image-2|retry]]",
  ].join("\n"));
  assert.doesNotMatch(next, /아직 문서 첨부로 저장되지 않았습니다|data:image|blob:|base64/u);
});

test("inline asset reference repairs Crepe empty upload image placeholders from linked image assets", () => {
  const body = [
    "# 두번째 문서",
    "",
    "[[Cabinet]]",
    "",
    "![]()",
    "",
    "![Upload file]()",
    "",
    "Upload file or paste link",
    "",
    "[[그저 그런 문서]]",
  ].join("\n");
  const next = repairUnattachedImageFallbackReferences(
    body,
    [
      { assetId: "image-1", label: "1.00", fileName: "1.00.png", mediaType: "image/png" },
      { assetId: "image-2", label: "retry", fileName: "retry.png", mediaType: "image/png" },
      { assetId: "pdf-1", label: "spec", fileName: "spec.pdf", mediaType: "application/pdf" },
    ],
  );

  assert.equal(next, [
    "# 두번째 문서",
    "",
    "[[Cabinet]]",
    "",
    "[[그저 그런 문서]]",
    "",
    "![[asset:image-1|1.00]]",
    "",
    "![[asset:image-2|retry]]",
  ].join("\n"));
  assert.doesNotMatch(next, /!\[[^\]\n]*\]\(\s*\)|Upload file|paste link|data:image|blob:|base64/u);
});

test("inline asset reference does not embed ordinary attached images without a failed upload fallback", () => {
  const body = "# 문서\n\n첨부 목록에만 둔 이미지";
  const next = repairUnattachedImageFallbackReferences(
    body,
    [{ assetId: "image-1", label: "diagram", fileName: "diagram.png", mediaType: "image/png" }],
  );

  assert.equal(next, body);
});

test("inline asset reference keeps ordinary image markdown and upload text when no empty upload placeholder exists", () => {
  const body = ["# 문서", "", "Upload file usage notes", "", "![diagram](https://example.com/diagram.png)"].join("\n");
  const next = repairUnattachedImageFallbackReferences(
    body,
    [{ assetId: "image-1", label: "diagram", fileName: "diagram.png", mediaType: "image/png" }],
  );

  assert.equal(next, body);
});
