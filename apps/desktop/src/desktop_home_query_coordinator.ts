import type { PersonalWorkspaceHomeModel } from "@sponzey-cabinet/ui";

type HomeQueryBoundary = Readonly<{
  load: () => Promise<PersonalWorkspaceHomeModel>;
  publish: (model: PersonalWorkspaceHomeModel) => void;
  failed: () => PersonalWorkspaceHomeModel;
}>;
export type HomeQueryOutcome = "Applied" | "Superseded";

export function createDesktopHomeLoadingModel(
  current: PersonalWorkspaceHomeModel,
  loading: PersonalWorkspaceHomeModel,
): PersonalWorkspaceHomeModel {
  return Object.freeze({ ...loading, workspaceId: current.workspaceId, recentDocuments: current.recentDocuments });
}

export function createDesktopHomeQueryCoordinator(boundary: HomeQueryBoundary) {
  let state: { kind: "Idle" } | { kind: "Loading"; ticket: object } | { kind: "Settled" } = { kind: "Idle" };
  return Object.freeze({
    async refresh(canApply: () => boolean = () => true): Promise<HomeQueryOutcome> {
      const ticket = Object.freeze({});
      state = { kind: "Loading", ticket };
      let result: { kind: "Loaded"; model: PersonalWorkspaceHomeModel } | { kind: "Failed" };
      try { result = { kind: "Loaded", model: await boundary.load() }; } catch { result = { kind: "Failed" }; }
      if (state.kind !== "Loading" || state.ticket !== ticket) return "Superseded";
      state = { kind: "Settled" };
      if (!canApply()) return "Superseded";
      boundary.publish(result.kind === "Loaded" ? result.model : boundary.failed());
      return "Applied";
    },
  });
}
