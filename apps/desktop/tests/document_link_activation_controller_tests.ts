import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

import {
  activateDocumentLink,
  type DocumentLinkActivationInput,
} from "../src/document_link_activation_controller.ts";
import type {
  DocumentLinkSuggestionProvider,
  DocumentLinkSuggestionQuery,
} from "../src/document_link_suggestion_controller.ts";

test("activation opens only one exact normalized selectable title", async () => {
  const opened: string[] = [];
  const requests: DocumentLinkSuggestionQuery[] = [];
  const result = await activateDocumentLink(input(
    provider(async (query) => {
      requests.push(query);
      return {
        requestGeneration: query.requestGeneration,
        completeness: "CompleteMatchSet",
        candidates: [
          {
            documentHandle: "doc-prefix",
            title: "캐비닛 설계",
            availability: "Selectable",
            insertionText: "[[캐비닛 설계]]",
          },
          {
            documentHandle: "doc-exact",
            title: "캐비닛",
            availability: "Selectable",
            insertionText: "[[캐비닛]]",
          },
        ],
      };
    }),
    "캐비닛",
    (handle) => opened.push(handle),
  ));

  assert.deepEqual(result, { status: "Opened", documentHandle: "doc-exact" });
  assert.deepEqual(opened, ["doc-exact"]);
  assert.deepEqual(requests, [{
    workspaceHandle: "workspace-1",
    currentDocumentHandle: "doc-current",
    normalizedQuery: "캐비닛",
    limit: 8,
    requestGeneration: 7,
  }]);
});

test("activation never opens prefix-only missing or ambiguous targets", async () => {
  let opened = 0;
  const onOpen = () => { opened += 1; };
  const prefixOnly = provider(async (query) => ({
    requestGeneration: query.requestGeneration,
    completeness: "CompleteMatchSet",
    candidates: [{
      documentHandle: "doc-prefix",
      title: "캐비닛 설계",
      availability: "Selectable",
      insertionText: "[[캐비닛 설계]]",
    }],
  }));
  const ambiguous = provider(async (query) => ({
    requestGeneration: query.requestGeneration,
    completeness: "CompleteMatchSet",
    candidates: [{
      documentHandle: "doc-duplicate",
      title: "중복",
      availability: "Ambiguous",
    }],
  }));

  assert.deepEqual(await activateDocumentLink(input(prefixOnly, "캐비닛", onOpen)), {
    status: "Missing",
  });
  assert.deepEqual(await activateDocumentLink(input(ambiguous, "중복", onOpen)), {
    status: "Ambiguous",
  });
  assert.deepEqual(await activateDocumentLink(input(prefixOnly, "   ", onOpen)), {
    status: "InvalidTarget",
  });
  assert.equal(opened, 0);
});

test("activation maps provider failures and stale generations without opening a document", async () => {
  let opened = 0;
  const onOpen = () => { opened += 1; };
  const failed = provider(async () => {
    throw new Error("private provider detail");
  });
  const stale = provider(async (query) => ({
    requestGeneration: query.requestGeneration - 1,
    completeness: "CompleteMatchSet",
    candidates: [{
      documentHandle: "doc-stale",
      title: "문서",
      availability: "Selectable",
      insertionText: "[[문서]]",
    }],
  }));

  assert.deepEqual(await activateDocumentLink(input(failed, "문서", onOpen)), {
    status: "Unavailable",
  });
  assert.deepEqual(await activateDocumentLink(input(stale, "문서", onOpen)), {
    status: "Stale",
  });
  assert.equal(opened, 0);
});

test("workbench resolves title targets instead of passing them directly as document IDs", async () => {
  const source = await readFile(
    new URL("../src/react_document_authoring_workbench.ts", import.meta.url),
    "utf8",
  );

  assert.match(source, /activateDocumentLink\(\{/u);
  assert.match(source, /target,\s*requestGeneration,/u);
  assert.match(source, /onOpen\(documentHandle\)/u);
  assert.doesNotMatch(
    source,
    /onOpenDocument\(target\)\s*\{\s*callbacksRef\.current\.onOpenLinkedDocument\?\.\(target\)/u,
  );
});

function input(
  suggestionProvider: DocumentLinkSuggestionProvider,
  target: string,
  onOpen: (documentHandle: string) => void,
): DocumentLinkActivationInput {
  return {
    workspaceHandle: "workspace-1",
    currentDocumentHandle: "doc-current",
    target,
    requestGeneration: 7,
    suggestionProvider,
    onOpen,
  };
}

function provider(
  search: DocumentLinkSuggestionProvider["search"],
): DocumentLinkSuggestionProvider {
  return { search };
}
