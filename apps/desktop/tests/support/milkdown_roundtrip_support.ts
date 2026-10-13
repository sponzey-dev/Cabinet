import { Editor, defaultValueCtx, rootCtx } from "@milkdown/core";
import { commonmark } from "@milkdown/preset-commonmark";
import { gfm } from "@milkdown/preset-gfm";
import { getMarkdown } from "@milkdown/utils";
import { Window } from "happy-dom";

export type MilkdownRoundTripStatus =
  | "Supported"
  | "RequiresCabinetPlugin"
  | "RequiresSourceFallback";

export type MilkdownRoundTripUnsupportedReason =
  | "wikilink"
  | "asset_reference"
  | "callout"
  | "blockquote"
  | "code_block"
  | "raw_html";

export interface MilkdownRoundTripClassification {
  readonly status: MilkdownRoundTripStatus;
  readonly reason?: MilkdownRoundTripUnsupportedReason;
}

export interface MilkdownRoundTripResult extends MilkdownRoundTripClassification {
  readonly inputMarkdown: string;
  readonly exportedMarkdown: string;
  readonly semanticMarkdown: string;
  readonly semanticRoundTripMarkdown: string;
}

export function classifyMilkdownRoundTripSyntax(
  markdown: string,
): MilkdownRoundTripClassification {
  if (/!\[\[asset:[^\]]+\]\]/u.test(markdown)) {
    return { status: "RequiresCabinetPlugin", reason: "asset_reference" };
  }
  if (/\[\[[^\]]+\]\]/u.test(markdown)) {
    return { status: "RequiresCabinetPlugin", reason: "wikilink" };
  }
  if (/^>\s*\[![^\]]+\]/mu.test(markdown)) {
    return { status: "RequiresSourceFallback", reason: "callout" };
  }
  if (/^ {0,3}(?:`{3,}|~{3,})[^\n]*$/mu.test(markdown)) {
    return { status: "RequiresSourceFallback", reason: "code_block" };
  }
  if (/^>\s?/mu.test(markdown)) {
    return { status: "RequiresSourceFallback", reason: "blockquote" };
  }
  if (/<[a-z][\s\S]*>/iu.test(markdown)) {
    return { status: "RequiresSourceFallback", reason: "raw_html" };
  }
  return { status: "Supported" };
}

export async function runMilkdownMarkdownRoundTrip(
  markdown: string,
): Promise<MilkdownRoundTripResult> {
  const classification = classifyMilkdownRoundTripSyntax(markdown);
  if (classification.status !== "Supported") {
    return {
      ...classification,
      inputMarkdown: markdown,
      exportedMarkdown: markdown,
      semanticMarkdown: normalizeMarkdownForSemanticComparison(markdown),
      semanticRoundTripMarkdown: normalizeMarkdownForSemanticComparison(markdown),
    };
  }

  const { root, restore } = createMilkdownTestDomRoot();
  const editor = await Editor
    .make()
    .config((ctx) => {
      ctx.set(rootCtx, root);
      ctx.set(defaultValueCtx, markdown);
    })
    .use(commonmark)
    .use(gfm)
    .create();

  try {
    const exportedMarkdown = editor.action(getMarkdown());
    return {
      status: "Supported",
      inputMarkdown: markdown,
      exportedMarkdown,
      semanticMarkdown: normalizeMarkdownForSemanticComparison(markdown),
      semanticRoundTripMarkdown: normalizeMarkdownForSemanticComparison(exportedMarkdown),
    };
  } finally {
    await editor.destroy(true);
    await waitForMilkdownCleanup();
    restore();
  }
}

function normalizeMarkdownForSemanticComparison(markdown: string): string {
  return normalizeGfmTableLines(markdown)
    .replace(/\r\n?/gu, "\n")
    .replace(/^\* \[/gmu, "- [")
    .replace(/\n{2,}(?=- \[[ x]\])/giu, "\n")
    .replace(/[ \t]+$/gmu, "")
    .replace(/\n{3,}/gu, "\n\n")
    .trim();
}

function waitForMilkdownCleanup(): Promise<void> {
  return new Promise((resolve) => {
    setTimeout(resolve, 100);
  });
}

function normalizeGfmTableLines(markdown: string): string {
  return markdown
    .replace(/\r\n?/gu, "\n")
    .split("\n")
    .map((line) => {
      if (!line.trim().startsWith("|") || !line.trim().endsWith("|")) {
        return line;
      }

      const cells = line
        .trim()
        .slice(1, -1)
        .split("|")
        .map((cell) => normalizeGfmTableCell(cell));

      return `| ${cells.join(" | ")} |`;
    })
    .join("\n");
}

function normalizeGfmTableCell(cell: string): string {
  const trimmed = cell.trim();
  if (/^:?-{1,}:?$/u.test(trimmed)) {
    const left = trimmed.startsWith(":") ? ":" : "";
    const right = trimmed.endsWith(":") ? ":" : "";
    return `${left}-${right}`;
  }
  return trimmed;
}

export function createMilkdownTestDomRoot(): {
  readonly root: HTMLElement;
  readonly restore: () => void;
} {
  const previousWindow = globalThis.window;
  const previousDocument = globalThis.document;
  const previousNavigator = globalThis.navigator;
  const previousHTMLElement = globalThis.HTMLElement;
  const previousElement = globalThis.Element;
  const previousSVGElement = globalThis.SVGElement;
  const previousMutationObserver = globalThis.MutationObserver;
  const previousAddEventListener = globalThis.addEventListener;
  const previousRemoveEventListener = globalThis.removeEventListener;
  const previousDispatchEvent = globalThis.dispatchEvent;
  const previousRequestAnimationFrame = globalThis.requestAnimationFrame;
  const previousCancelAnimationFrame = globalThis.cancelAnimationFrame;
  const previousEvent = globalThis.Event;
  const previousCustomEvent = globalThis.CustomEvent;

  const testWindow = new Window();
  const root = testWindow.document.createElement("div");
  testWindow.document.body.appendChild(root);

  Object.defineProperty(globalThis, "window", { value: testWindow, configurable: true });
  Object.defineProperty(globalThis, "document", { value: testWindow.document, configurable: true });
  Object.defineProperty(globalThis, "navigator", { value: testWindow.navigator, configurable: true });
  Object.defineProperty(globalThis, "HTMLElement", { value: testWindow.HTMLElement, configurable: true });
  Object.defineProperty(globalThis, "Element", { value: testWindow.Element, configurable: true });
  Object.defineProperty(globalThis, "SVGElement", { value: testWindow.SVGElement, configurable: true });
  Object.defineProperty(globalThis, "MutationObserver", { value: testWindow.MutationObserver, configurable: true });
  Object.defineProperty(globalThis, "addEventListener", {
    value: testWindow.addEventListener.bind(testWindow),
    configurable: true,
  });
  Object.defineProperty(globalThis, "removeEventListener", {
    value: testWindow.removeEventListener.bind(testWindow),
    configurable: true,
  });
  Object.defineProperty(globalThis, "dispatchEvent", {
    value: testWindow.dispatchEvent.bind(testWindow),
    configurable: true,
  });
  Object.defineProperty(globalThis, "requestAnimationFrame", {
    value: testWindow.requestAnimationFrame.bind(testWindow),
    configurable: true,
  });
  Object.defineProperty(globalThis, "cancelAnimationFrame", {
    value: testWindow.cancelAnimationFrame.bind(testWindow),
    configurable: true,
  });
  Object.defineProperty(globalThis, "Event", { value: testWindow.Event, configurable: true });
  Object.defineProperty(globalThis, "CustomEvent", { value: testWindow.CustomEvent, configurable: true });

  return {
    root,
    restore() {
      restoreGlobal("window", previousWindow);
      restoreGlobal("document", previousDocument);
      restoreGlobal("navigator", previousNavigator);
      restoreGlobal("HTMLElement", previousHTMLElement);
      restoreGlobal("Element", previousElement);
      restoreGlobal("SVGElement", previousSVGElement);
      restoreGlobal("MutationObserver", previousMutationObserver);
      restoreGlobal("addEventListener", previousAddEventListener);
      restoreGlobal("removeEventListener", previousRemoveEventListener);
      restoreGlobal("dispatchEvent", previousDispatchEvent);
      restoreGlobal("requestAnimationFrame", previousRequestAnimationFrame);
      restoreGlobal("cancelAnimationFrame", previousCancelAnimationFrame);
      restoreGlobal("Event", previousEvent);
      restoreGlobal("CustomEvent", previousCustomEvent);
      testWindow.close();
    },
  };
}

function restoreGlobal(
  key:
    | "window"
    | "document"
    | "navigator"
    | "HTMLElement"
    | "MutationObserver"
    | "addEventListener"
    | "removeEventListener"
    | "dispatchEvent"
    | "Event"
    | "CustomEvent",
  value: unknown,
): void {
  if (value === undefined) {
    if (
      key === "addEventListener" ||
      key === "removeEventListener" ||
      key === "dispatchEvent"
    ) {
      Object.defineProperty(globalThis, key, { value: () => undefined, configurable: true });
      return;
    }
    Reflect.deleteProperty(globalThis, key);
    return;
  }
  Object.defineProperty(globalThis, key, { value, configurable: true });
}
