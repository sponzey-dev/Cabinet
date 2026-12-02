import React from "react";
import { Plus, RotateCcw, Settings, Trash2, X } from "lucide-react";

import {
  createDefaultDesktopGraphPreference,
  parseDesktopGraphPreference,
  type DesktopGraphGroupColor,
  type DesktopGraphModePreference,
  type DesktopGraphPreference,
  type DesktopGraphPreferenceMode,
} from "./desktop_graph_preference.ts";

export function updateDesktopGraphModePreference(
  preference: DesktopGraphPreference,
  mode: DesktopGraphPreferenceMode,
  patch: Partial<DesktopGraphModePreference>,
): DesktopGraphPreference {
  const parsed = parseDesktopGraphPreference({
    ...preference,
    [mode]: { ...preference[mode], ...patch },
  });
  return parsed.valid ? parsed.preference : preference;
}

export function resetDesktopGraphModePreference(
  preference: DesktopGraphPreference,
  mode: DesktopGraphPreferenceMode,
): DesktopGraphPreference {
  const defaults = createDefaultDesktopGraphPreference();
  return updateDesktopGraphModePreference(preference, mode, defaults[mode]);
}

export function ReactGraphSettingsPanel({
  mode,
  preference,
  initiallyOpen = false,
  onPreferenceChanged,
}: {
  readonly mode: DesktopGraphPreferenceMode;
  readonly preference: DesktopGraphPreference;
  readonly initiallyOpen?: boolean;
  readonly onPreferenceChanged: (preference: DesktopGraphPreference) => void;
}): React.ReactElement {
  const e = React.createElement;
  const [open, setOpen] = React.useState(initiallyOpen);
  const selected = preference[mode];
  const update = (patch: Partial<DesktopGraphModePreference>) => {
    onPreferenceChanged(updateDesktopGraphModePreference(preference, mode, patch));
  };
  const ranges = [
    ["labelFadePercent", "라벨 흐림", 0, 200, selected.display.labelFadePercent, "display"],
    ["nodeScalePercent", "노드 크기", 50, 200, selected.display.nodeScalePercent, "display"],
    ["linkThicknessPercent", "연결선 굵기", 25, 300, selected.display.linkThicknessPercent, "display"],
    ["centerStrengthPercent", "중앙 정렬", 0, 200, selected.forces.centerStrengthPercent, "forces"],
    ["repelStrengthPercent", "노드 반발력", 0, 200, selected.forces.repelStrengthPercent, "forces"],
    ["linkStrengthPercent", "연결 강도", 0, 200, selected.forces.linkStrengthPercent, "forces"],
    ["linkDistancePercent", "연결 거리", 25, 300, selected.forces.linkDistancePercent, "forces"],
  ] as const;

  return e(
    "div",
    { className: "graph-settings-anchor" },
    e(
      "button",
      {
        type: "button",
        className: "graph-settings-trigger",
        "aria-label": "지식 지도 설정",
        title: "지식 지도 설정",
        "aria-expanded": open,
        onClick: () => setOpen((current) => !current),
      },
      e(Settings, { size: 16, "aria-hidden": true }),
    ),
    open
      ? e(
          "aside",
          { className: "graph-settings-panel", role: "dialog", "aria-label": "지식 지도 설정" },
          e(
            "header",
            null,
            e("h2", null, "지식 지도 설정"),
            e("button", {
              type: "button",
              "aria-label": "설정 닫기",
              title: "설정 닫기",
              onClick: () => setOpen(false),
            }, e(X, { size: 16, "aria-hidden": true })),
          ),
          e(
            "section",
            null,
            e("h3", null, "필터"),
            mode === "local"
              ? e(
                  "label",
                  null,
                  e("span", null, "관계 깊이"),
                  e("select", {
                    "data-setting": "local-depth",
                    value: selected.depth,
                    onChange: (event: React.ChangeEvent<HTMLSelectElement>) => update({
                      depth: Number(event.currentTarget.value) === 2 ? 2 : 1,
                    }),
                  }, e("option", { value: 1 }, "1단계"), e("option", { value: 2 }, "2단계")),
                )
              : null,
            checkControl("미해결 링크", selected.includeUnresolved, (checked) => update({ includeUnresolved: checked })),
            checkControl("첨부 파일", selected.includeAssets, (checked) => update({ includeAssets: checked })),
            checkControl("외부 링크", selected.includeExternal, (checked) => update({ includeExternal: checked })),
            checkControl("태그 노드", selected.includeTags, (checked) => update({ includeTags: checked })),
            mode === "global"
              ? checkControl("고아 문서 표시", selected.showOrphans, (checked) => update({ showOrphans: checked }))
              : null,
            mode === "global"
              ? checkControl("현재 문서만", selected.existingDocumentsOnly, (checked) =>
                  update({ existingDocumentsOnly: checked }))
              : null,
          ),
          e(
            "section",
            null,
            e(
              "div",
              { className: "graph-settings-section-heading" },
              e("h3", null, "그룹"),
              e("button", {
                type: "button",
                "aria-label": "그룹 추가",
                title: "그룹 추가",
                onClick: () => update({ groups: appendDefaultGroup(selected.groups) }),
              }, e(Plus, { size: 14, "aria-hidden": true })),
            ),
            selected.groups.length === 0 ? e("p", null, "정의된 그룹 없음") : null,
            selected.groups.map((group, index) => e(
              "div",
              { className: "graph-settings-group", key: group.id },
              checkControl(`그룹 ${index + 1} 사용`, group.enabled, (enabled) => update({
                groups: selected.groups.map((candidate) => candidate.id === group.id ? { ...candidate, enabled } : candidate),
              })),
              e("label", null, e("span", null, `그룹 ${index + 1} 검색식`), e("input", {
                value: group.query,
                maxLength: 256,
                onChange: (event: React.ChangeEvent<HTMLInputElement>) => update({
                  groups: selected.groups.map((candidate) => candidate.id === group.id
                    ? { ...candidate, query: event.currentTarget.value || candidate.query }
                    : candidate),
                }),
              })),
              e("label", null, e("span", null, "색상"), e("select", {
                value: group.color,
                onChange: (event: React.ChangeEvent<HTMLSelectElement>) => update({
                  groups: selected.groups.map((candidate) => candidate.id === group.id
                    ? { ...candidate, color: event.currentTarget.value as DesktopGraphGroupColor }
                    : candidate),
                }),
              }, ["teal", "blue", "amber", "rose", "gray", "violet"].map((color) =>
                e("option", { value: color, key: color }, color)))),
              e("button", {
                type: "button",
                "aria-label": `그룹 ${index + 1} 삭제`,
                title: `그룹 ${index + 1} 삭제`,
                onClick: () => update({ groups: selected.groups.filter((candidate) => candidate.id !== group.id) }),
              }, e(Trash2, { size: 14, "aria-hidden": true })),
            )),
          ),
          e(
            "section",
            null,
            e("h3", null, "표시"),
            checkControl("방향 화살표", selected.display.arrows, (arrows) => update({
              display: { ...selected.display, arrows },
            })),
            ranges.filter((range) => range[5] === "display").map((range) =>
              rangeControl(range, (value) => update({ display: { ...selected.display, [range[0]]: value } }))),
          ),
          e(
            "section",
            null,
            e("h3", null, "물리 효과"),
            ranges.filter((range) => range[5] === "forces").map((range) =>
              rangeControl(range, (value) => update({ forces: { ...selected.forces, [range[0]]: value } }))),
          ),
          e(
            "button",
            {
              type: "button",
              className: "graph-settings-reset",
              "data-action": "reset-graph-settings",
              onClick: () => onPreferenceChanged(resetDesktopGraphModePreference(preference, mode)),
            },
            e(RotateCcw, { size: 14, "aria-hidden": true }),
            "현재 보기 기본값 복원",
          ),
        )
      : null,
  );
}

function checkControl(label: string, checked: boolean, onChange: (checked: boolean) => void) {
  return React.createElement(
    "label",
    { className: "graph-settings-check" },
    React.createElement("input", {
      type: "checkbox",
      checked,
      onChange: (event: React.ChangeEvent<HTMLInputElement>) => onChange(event.currentTarget.checked),
    }),
    React.createElement("span", null, label),
  );
}

function rangeControl(
  range: readonly [string, string, number, number, number, "display" | "forces"],
  onChange: (value: number) => void,
) {
  return React.createElement(
    "label",
    { className: "graph-settings-range", key: range[0] },
    React.createElement("span", null, range[1]),
    React.createElement("output", null, `${range[4]}%`),
    React.createElement("input", {
      type: "range",
      min: range[2],
      max: range[3],
      value: range[4],
      "aria-label": range[1],
      "aria-valuenow": range[4],
      onChange: (event: React.ChangeEvent<HTMLInputElement>) => onChange(Number(event.currentTarget.value)),
    }),
  );
}

function appendDefaultGroup(groups: readonly DesktopGraphModePreference["groups"][number][]) {
  const priority = groups.reduce((highest, group) => Math.max(highest, group.priority), -1) + 1;
  let suffix = groups.length + 1;
  while (groups.some((group) => group.id === `group-${suffix}`)) suffix += 1;
  return [...groups, {
    id: `group-${suffix}`,
    query: "tag:새그룹",
    color: "teal" as const,
    priority,
    enabled: true,
  }];
}
