export interface MilkdownCabinetAssetPluginContract {
  readonly pluginName: "cabinet-asset-reference-chip";
  readonly tokenKind: "asset_reference";
  readonly supportedActions: readonly ["OpenAssetPreview", "OpenSourceEditor"];
}

export function createMilkdownCabinetAssetPluginContract(): MilkdownCabinetAssetPluginContract {
  return {
    pluginName: "cabinet-asset-reference-chip",
    tokenKind: "asset_reference",
    supportedActions: ["OpenAssetPreview", "OpenSourceEditor"],
  };
}
