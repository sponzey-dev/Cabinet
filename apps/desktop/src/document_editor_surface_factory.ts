import {
  createCrepeDocumentSurfaceAdapter,
} from "./crepe_document_surface.ts";
import type {
  MilkdownDocumentSurfaceAdapter,
  MilkdownDocumentSurfaceAdapterOptions,
} from "./milkdown_document_surface.ts";

export const DEFAULT_DOCUMENT_EDITOR_RUNTIME_KIND = "milkdown-crepe";

export function createDefaultDocumentEditorSurfaceAdapter(
  options: MilkdownDocumentSurfaceAdapterOptions,
): MilkdownDocumentSurfaceAdapter {
  return createCrepeDocumentSurfaceAdapter(options);
}
