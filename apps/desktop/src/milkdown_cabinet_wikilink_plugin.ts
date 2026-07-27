export interface MilkdownCabinetWikilinkPluginContract {
  readonly pluginName: "cabinet-wikilink-chip";
  readonly tokenKind: "wikilink";
  readonly supportedActions: readonly ["OpenLinkedDocument", "OpenSourceEditor"];
}

export function createMilkdownCabinetWikilinkPluginContract(): MilkdownCabinetWikilinkPluginContract {
  return {
    pluginName: "cabinet-wikilink-chip",
    tokenKind: "wikilink",
    supportedActions: ["OpenLinkedDocument", "OpenSourceEditor"],
  };
}
