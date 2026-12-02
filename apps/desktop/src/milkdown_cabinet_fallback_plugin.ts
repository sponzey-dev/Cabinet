export interface MilkdownCabinetFallbackPluginContract {
  readonly pluginName: "cabinet-source-fallback";
  readonly tokenKind: "source_fallback";
  readonly supportedActions: readonly ["OpenSourceEditor"];
}

export function createMilkdownCabinetFallbackPluginContract(): MilkdownCabinetFallbackPluginContract {
  return {
    pluginName: "cabinet-source-fallback",
    tokenKind: "source_fallback",
    supportedActions: ["OpenSourceEditor"],
  };
}
