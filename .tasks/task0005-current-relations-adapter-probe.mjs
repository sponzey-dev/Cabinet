import assert from 'node:assert/strict';
import { writeFile } from 'node:fs/promises';
import { createLocalDesktopCommandClient } from '@sponzey-cabinet/client-core';
import { createTauriDiscoveryTransport } from '../apps/desktop/src/tauri_discovery_transport.ts';
import { createDesktopGraphSnapshot, requestDesktopGraphLoad, loadDesktopKnowledgeGraph } from '../apps/desktop/src/desktop_graph_controller.ts';
import { createTauriDocumentBacklinksClient } from '../apps/desktop/src/tauri_document_backlinks_transport.ts';
import { createDesktopLinkOverviewSnapshot, requestDesktopLinkOverviewLoad, requestDesktopLinkOverviewNextPage, loadDesktopLinkOverview } from '../apps/desktop/src/desktop_link_overview_controller.ts';

// Same topology as the Native two-hop fixture; this is not an actual Native/UI invocation.
const node = id => ({ id, kind: 'document', label: 'Synthetic title', breadcrumbLabel: '', availability: 'available', canNavigate: true, tags: [] });
const edge = (id, sourceId, targetId) => ({ id, sourceId, targetId, kind: 'document_link' });
let graphCases = 0;
for (const status of ['clean', 'degraded']) {
  const data = {
    centerDocumentId: 'target', status,
    nodes: ['target', 'source', 'third'].map(node),
    edges: [
      edge('link-0', 'target', 'source'),
      edge('incoming:6:source:link-0', 'source', 'target'),
      edge('incoming:6:source:link-1', 'source', 'target'),
      edge('incoming:6:source:link-2', 'source', 'third'),
    ],
    stats: { candidateCount: 3, filteredCount: 0 }, freshnessRevision: 'target-v1',
  };
  const calls = [];
  const client = createLocalDesktopCommandClient(createTauriDiscoveryTransport(async (command, args) => {
    calls.push({ command, args });
    return { ok: true, data };
  }));
  const loading = requestDesktopGraphLoad(createDesktopGraphSnapshot('workspace-1'), {
    centerDocumentId: 'target', depth: 2, direction: 'outgoing', includeUnresolved: false, includeAssets: false,
  });
  const result = await loadDesktopKnowledgeGraph(client, loading);
  assert.equal(result.state, status === 'clean' ? 'Ready' : 'Stale');
  assert.deepEqual(result.graph, data);
  assert.equal(result.graph.nodes.length, 3);
  assert.equal(result.graph.edges.length, 4);
  assert.ok(result.graph.edges.some(e => e.sourceId === 'source' && e.targetId === 'third'));
  assert.equal(new Set(result.graph.edges.map(e => e.id)).size, 4);
  assert.equal(result.selectedNodeId, 'target');
  assert.equal(calls.length, 1);
  assert.equal(calls[0].command, 'get_desktop_knowledge_graph');
  assert.equal(calls[0].args.request.payload.depth, 2);
  graphCases++;
}

const initial = () => requestDesktopLinkOverviewLoad(createDesktopLinkOverviewSnapshot('workspace-1', 'target'));
const unavailable = createTauriDocumentBacklinksClient(async () => ({
  ok: false, errorCode: 'LINK_OVERVIEW_PROJECTION_UNAVAILABLE', retryable: true,
}));
const failed = await loadDesktopLinkOverview(unavailable, initial());
assert.equal(failed.state, 'Failed');
assert.equal(failed.errorCode, 'LINK_OVERVIEW_PROJECTION_UNAVAILABLE');
assert.equal(failed.retryable, true);
assert.equal(failed.panel, undefined);

const cursors = [];
const paged = createTauriDocumentBacklinksClient(async (_command, args) => {
  cursors.push(args.request.cursor);
  const last = args.request.cursor === '50';
  return { ok: true, data: {
    queryName: 'get-link-overview', workspaceId: 'workspace-1', documentId: 'target',
    backlinks: last ? [{ workspaceId: 'workspace-1', sourceDocumentId: 'source', targetDocumentId: 'target', sourceTitle: 'Synthetic source', sourcePath: '' }] : [],
    ...(last ? {} : { nextCursor: '50' }),
  }};
});
const first = await loadDesktopLinkOverview(paged, initial());
assert.equal(first.state, 'Ready');
assert.equal(first.panel.backlinks.length, 0);
assert.equal(first.nextCursor, '50');
const second = await loadDesktopLinkOverview(paged, requestDesktopLinkOverviewNextPage(first));
assert.equal(second.state, 'Ready');
assert.equal(second.panel.backlinks.length, 1);
assert.equal(second.nextCursor, undefined);
assert.deepEqual(cursors, [null, '50']);

const result = {
  graphCases, twoHopAndParallelEdgesPreserved: true, degradedGraphRemainsStale: true,
  unavailableBacklinkIsRetryableFailure: true, emptyFilteredPageKeepsContinuation: true,
  nextPageContainsCurrentSource: true, fixture: 'synthetic-injected-invoker',
  actualNativeInvocation: false, actualAppUI: 'NOT_RUN', liveAppTouched: false, productSourceChanged: false,
};
await writeFile('.tasks/task0005-current-relations-adapter-probe.json', JSON.stringify(result, null, 2) + '\n', { flag: 'wx', mode: 0o600 });
console.log(JSON.stringify(result));
