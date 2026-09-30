use crate::local_atomic_file::write_text_atomically;
use cabinet_domain::document::{
    DocumentBody, DocumentBodyPolicy, DocumentId, DocumentPath, DocumentTitle,
};
use cabinet_domain::workspace::WorkspaceId;
use cabinet_domain::{access_context::TrustedAccessContext, tool::ToolScope};
use cabinet_ports::knowledge_search::{
    KnowledgeCitationAnchor, KnowledgePresentationTitle, KnowledgeResourceHandle,
    KnowledgeSearchCursor, KnowledgeSearchPage, KnowledgeSearchPort, KnowledgeSearchPortError,
    KnowledgeSearchQuery, KnowledgeSearchResult, KnowledgeSnippet, KnowledgeSourceKind,
    KnowledgeSourceRevision,
};
use cabinet_ports::search_index::{
    SearchDocumentRecord, SearchIndex, SearchIndexError, SearchPage, SearchQuery, SearchResult,
};
use sha2::{Digest, Sha256};
use std::{cmp::Reverse, fs, io::ErrorKind, path::PathBuf};

const HEADER: &str = "schema\t1";

#[derive(Debug, Clone)]
pub struct DurableLocalSearchIndex {
    root: PathBuf,
    body_policy: DocumentBodyPolicy,
}

impl DurableLocalSearchIndex {
    pub fn new(root: PathBuf, body_policy: DocumentBodyPolicy) -> Self {
        Self { root, body_policy }
    }

    fn path(&self, workspace_id: &WorkspaceId) -> PathBuf {
        self.root
            .join("search-projections")
            .join(format!("{}.snapshot", hex(workspace_id.as_str())))
    }

    fn references_path(&self, workspace_id: &WorkspaceId) -> PathBuf {
        self.root
            .join("knowledge-references")
            .join(format!("{}.snapshot", hex(workspace_id.as_str())))
    }

    fn records(
        &self,
        workspace_id: &WorkspaceId,
    ) -> Result<Vec<SearchDocumentRecord>, SearchIndexError> {
        match fs::read_to_string(self.path(workspace_id)) {
            Ok(content) => decode(&content, self.body_policy),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
            Err(_) => Err(SearchIndexError::StorageUnavailable),
        }
    }

    fn replace(
        &self,
        workspace_id: &WorkspaceId,
        records: &[SearchDocumentRecord],
    ) -> Result<(), SearchIndexError> {
        write_text_atomically(&self.path(workspace_id), encode(records))
            .map_err(|_| SearchIndexError::StorageUnavailable)?;
        self.replace_references(workspace_id, records)
    }

    fn replace_references(
        &self,
        workspace_id: &WorkspaceId,
        records: &[SearchDocumentRecord],
    ) -> Result<(), SearchIndexError> {
        let content = records
            .iter()
            .map(|record| {
                format!(
                    "reference\t{}\t{}\t{}",
                    resource_payload(workspace_id, record.document_id()),
                    hex(record.document_id().as_str()),
                    record_content_digest(
                        record.document_id(),
                        record.title().as_str(),
                        record.body().as_str(),
                    )
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let payload = if content.is_empty() {
            String::new()
        } else {
            format!("{content}\n")
        };
        let snapshot = format!(
            "{HEADER}\nchecksum\t{:016x}\n{payload}",
            checksum(payload.as_bytes())
        );
        write_text_atomically(&self.references_path(workspace_id), snapshot)
            .map(|_| ())
            .map_err(|_| SearchIndexError::StorageUnavailable)
    }

    fn reference_records(
        &self,
        workspace_id: &WorkspaceId,
    ) -> Result<Vec<(String, DocumentId, String)>, SearchIndexError> {
        let content = match fs::read_to_string(self.references_path(workspace_id)) {
            Ok(content) => content,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(_) => return Err(SearchIndexError::StorageUnavailable),
        };
        decode_references(&content)
    }

    pub fn resolve_current_resource(
        &self,
        workspace_id: &WorkspaceId,
        resource: &KnowledgeResourceHandle,
    ) -> Result<Option<DocumentId>, SearchIndexError> {
        let Some(payload) = resource.as_str().strip_prefix("resource:v1:") else {
            return Ok(None);
        };
        Ok(self
            .reference_records(workspace_id)?
            .into_iter()
            .find_map(|(candidate, document_id, _)| (candidate == payload).then_some(document_id)))
    }

    pub fn resource_for_current_document(
        &self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> Result<Option<KnowledgeResourceHandle>, SearchIndexError> {
        let payload = resource_payload(workspace_id, document_id);
        let exists = self
            .reference_records(workspace_id)?
            .iter()
            .any(|(candidate, id, _)| candidate == &payload && id == document_id);
        exists
            .then(|| KnowledgeResourceHandle::new(&format!("resource:v1:{payload}")))
            .transpose()
            .map_err(|_| SearchIndexError::CorruptedIndex)
    }

    pub fn is_current_resource_fresh(
        &self,
        workspace_id: &WorkspaceId,
        resource: &KnowledgeResourceHandle,
        document_id: &DocumentId,
        title: &str,
        markdown: &str,
    ) -> Result<bool, SearchIndexError> {
        let Some(payload) = resource.as_str().strip_prefix("resource:v1:") else {
            return Ok(false);
        };
        Ok(self
            .reference_records(workspace_id)?
            .into_iter()
            .any(|(candidate, id, digest)| {
                candidate == payload
                    && &id == document_id
                    && digest == record_content_digest(document_id, title, markdown)
            }))
    }

    pub fn current_source_revision(
        &self,
        workspace_id: &WorkspaceId,
    ) -> Result<KnowledgeSourceRevision, SearchIndexError> {
        let records = self.records(workspace_id)?;
        if !references_match(
            workspace_id,
            &records,
            &self.reference_records(workspace_id)?,
        ) {
            return Err(SearchIndexError::CorruptedIndex);
        }
        source_revision(&records).map_err(|_| SearchIndexError::CorruptedIndex)
    }
}

impl SearchIndex for DurableLocalSearchIndex {
    fn upsert_document(
        &mut self,
        workspace_id: &WorkspaceId,
        record: SearchDocumentRecord,
    ) -> Result<(), SearchIndexError> {
        let mut records = self.records(workspace_id)?;
        records.retain(|current| current.document_id() != record.document_id());
        records.push(record);
        records.sort_by(|left, right| {
            left.document_id()
                .as_str()
                .cmp(right.document_id().as_str())
        });
        self.replace(workspace_id, &records)
    }

    fn delete_document(
        &mut self,
        workspace_id: &WorkspaceId,
        document_id: &DocumentId,
    ) -> Result<(), SearchIndexError> {
        let mut records = self.records(workspace_id)?;
        records.retain(|record| record.document_id() != document_id);
        self.replace(workspace_id, &records)
    }

    fn search(
        &self,
        workspace_id: &WorkspaceId,
        query: SearchQuery,
    ) -> Result<SearchPage, SearchIndexError> {
        let query_text = query.text().to_lowercase();
        let mut scored = self
            .records(workspace_id)?
            .into_iter()
            .filter_map(|record| {
                let score = score_record(&record, &query_text);
                (score > 0).then_some((score, record))
            })
            .collect::<Vec<_>>();
        scored.sort_by_key(|(score, record)| {
            (
                Reverse(*score),
                record.title().as_str().to_lowercase(),
                record.document_id().as_str().to_string(),
            )
        });
        let results = scored
            .into_iter()
            .take(query.limit())
            .map(|(score, record)| {
                SearchResult::new(
                    record.document_id().clone(),
                    record.title().clone(),
                    record.path().clone(),
                    &snippet(&record, &query_text),
                    score,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(SearchPage::new(results))
    }
}

impl KnowledgeSearchPort for DurableLocalSearchIndex {
    fn search_current(
        &self,
        context: &TrustedAccessContext,
        query: KnowledgeSearchQuery,
    ) -> Result<KnowledgeSearchPage, KnowledgeSearchPortError> {
        if !context.allows(ToolScope::Search) {
            return Err(KnowledgeSearchPortError::AccessDenied);
        }
        if !query
            .source_kinds()
            .contains(&KnowledgeSourceKind::Document)
        {
            return empty_knowledge_page();
        }

        let records = self
            .records(context.workspace())
            .map_err(map_knowledge_search_index_error)?;
        if !references_match(
            context.workspace(),
            &records,
            &self
                .reference_records(context.workspace())
                .map_err(map_knowledge_search_index_error)?,
        ) {
            return Err(KnowledgeSearchPortError::IndexStale);
        }
        let revision = source_revision(&records)?;
        let offset = cursor_offset(query.cursor(), &revision)?;
        let query_text = query.text();
        let mut scored = records
            .iter()
            .filter_map(|record| {
                let score = score_record(record, query_text);
                (score > 0).then_some((score, record))
            })
            .collect::<Vec<_>>();
        scored.sort_by_key(|(score, record)| {
            (
                Reverse(*score),
                record.title().as_str().to_lowercase(),
                record.document_id().as_str().to_string(),
            )
        });
        if offset > scored.len() {
            return Err(KnowledgeSearchPortError::IndexStale);
        }
        let end = offset.saturating_add(query.limit()).min(scored.len());
        let results = scored[offset..end]
            .iter()
            .map(|(_, record)| knowledge_result(context.workspace(), record, &revision, query_text))
            .collect::<Result<Vec<_>, _>>()?;
        let next_cursor = (end < scored.len())
            .then(|| {
                KnowledgeSearchCursor::new(&format!(
                    "search:v1:{}_{end}",
                    revision_payload(&revision)
                ))
            })
            .transpose()
            .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)?;
        KnowledgeSearchPage::new(results, revision, next_cursor)
            .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)
    }
}

fn empty_knowledge_page() -> Result<KnowledgeSearchPage, KnowledgeSearchPortError> {
    let revision = source_revision(&[])?;
    KnowledgeSearchPage::new(Vec::new(), revision, None)
        .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)
}

fn source_revision(
    records: &[SearchDocumentRecord],
) -> Result<KnowledgeSourceRevision, KnowledgeSearchPortError> {
    let mut digest = Sha256::new();
    digest.update(b"cabinet-local-knowledge-search-v1");
    for record in records {
        digest.update(record.document_id().as_str().as_bytes());
        digest.update([0]);
        digest.update(record.title().as_str().as_bytes());
        digest.update([0]);
        digest.update(record.path().as_str().as_bytes());
        digest.update([0]);
        digest.update(record.body().as_str().as_bytes());
        digest.update([0]);
    }
    KnowledgeSourceRevision::new(&format!("source-revision:v1:{:x}", digest.finalize()))
        .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)
}

fn cursor_offset(
    cursor: Option<&KnowledgeSearchCursor>,
    revision: &KnowledgeSourceRevision,
) -> Result<usize, KnowledgeSearchPortError> {
    let Some(cursor) = cursor else { return Ok(0) };
    let Some(payload) = cursor.as_str().strip_prefix("search:v1:") else {
        return Err(KnowledgeSearchPortError::IndexStale);
    };
    let Some((cursor_revision, offset)) = payload.rsplit_once('_') else {
        return Err(KnowledgeSearchPortError::IndexStale);
    };
    if cursor_revision != revision_payload(revision) {
        return Err(KnowledgeSearchPortError::IndexStale);
    }
    offset
        .parse::<usize>()
        .map_err(|_| KnowledgeSearchPortError::IndexStale)
}

fn revision_payload(revision: &KnowledgeSourceRevision) -> &str {
    revision
        .as_str()
        .strip_prefix("source-revision:v1:")
        .unwrap_or("")
}

fn knowledge_result(
    workspace: &WorkspaceId,
    record: &SearchDocumentRecord,
    revision: &KnowledgeSourceRevision,
    query: &str,
) -> Result<KnowledgeSearchResult, KnowledgeSearchPortError> {
    let resource_payload = resource_payload(workspace, record.document_id());
    let resource = KnowledgeResourceHandle::new(&format!("resource:v1:{resource_payload}"))
        .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)?;
    let citation = KnowledgeCitationAnchor::new(&format!(
        "citation:v1:{}",
        opaque_digest(&[resource.as_str(), revision.as_str(), query])
    ))
    .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)?;
    let title = KnowledgePresentationTitle::new(record.title().as_str())
        .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)?;
    let snippet = KnowledgeSnippet::new(&bounded_snippet(record, query))
        .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)?;
    Ok(KnowledgeSearchResult::new(
        resource,
        title,
        snippet,
        citation,
        revision.clone(),
        KnowledgeSourceKind::Document,
    ))
}

fn bounded_snippet(record: &SearchDocumentRecord, query: &str) -> String {
    let value = snippet(record, query);
    const MAX_CHARS: usize = 600;
    if value.chars().count() <= MAX_CHARS {
        return value;
    }
    let mut bounded = value.chars().take(MAX_CHARS - 1).collect::<String>();
    bounded.push('…');
    bounded
}

fn opaque_digest(parts: &[&str]) -> String {
    let mut digest = Sha256::new();
    digest.update(b"cabinet-opaque-reference-v1");
    for part in parts {
        digest.update(part.as_bytes());
        digest.update([0]);
    }
    format!("{:x}", digest.finalize())
}

fn resource_payload(workspace: &WorkspaceId, document_id: &DocumentId) -> String {
    opaque_digest(&[workspace.as_str(), document_id.as_str()])
}

fn record_content_digest(document_id: &DocumentId, title: &str, markdown: &str) -> String {
    opaque_digest(&["current-content", document_id.as_str(), title, markdown])
}

fn references_match(
    workspace: &WorkspaceId,
    records: &[SearchDocumentRecord],
    references: &[(String, DocumentId, String)],
) -> bool {
    if records.len() != references.len() {
        return false;
    }
    records.iter().all(|record| {
        references.iter().any(|(payload, document_id, digest)| {
            payload == &resource_payload(workspace, record.document_id())
                && document_id == record.document_id()
                && digest
                    == &record_content_digest(
                        record.document_id(),
                        record.title().as_str(),
                        record.body().as_str(),
                    )
        })
    })
}

fn decode_references(content: &str) -> Result<Vec<(String, DocumentId, String)>, SearchIndexError> {
    let mut lines = content.lines();
    if lines.next() != Some(HEADER) {
        return Err(SearchIndexError::CorruptedIndex);
    }
    let expected = lines
        .next()
        .and_then(|line| line.strip_prefix("checksum\t"))
        .and_then(|value| u64::from_str_radix(value, 16).ok())
        .ok_or(SearchIndexError::CorruptedIndex)?;
    let remaining = lines.collect::<Vec<_>>();
    let payload = if remaining.is_empty() {
        String::new()
    } else {
        format!("{}\n", remaining.join("\n"))
    };
    if checksum(payload.as_bytes()) != expected {
        return Err(SearchIndexError::CorruptedIndex);
    }
    remaining
        .into_iter()
        .map(|line| {
            let fields = line.split('\t').collect::<Vec<_>>();
            let ["reference", payload, encoded_id, digest] = fields.as_slice() else {
                return Err(SearchIndexError::CorruptedIndex);
            };
            if payload.is_empty()
                || !payload.chars().all(|character| {
                    character.is_ascii_alphanumeric() || character == '-' || character == '_'
                })
            {
                return Err(SearchIndexError::CorruptedIndex);
            }
            let document_id = DocumentId::new(&unhex(encoded_id)?)
                .map_err(|_| SearchIndexError::CorruptedIndex)?;
            if digest.len() != 64
                || !digest
                    .chars()
                    .all(|character| character.is_ascii_hexdigit())
            {
                return Err(SearchIndexError::CorruptedIndex);
            }
            Ok(((*payload).to_string(), document_id, (*digest).to_string()))
        })
        .collect()
}

fn map_knowledge_search_index_error(error: SearchIndexError) -> KnowledgeSearchPortError {
    match error {
        SearchIndexError::StorageUnavailable => KnowledgeSearchPortError::StorageUnavailable,
        SearchIndexError::CorruptedIndex => KnowledgeSearchPortError::CorruptedProjection,
        SearchIndexError::InvalidQuery
        | SearchIndexError::InvalidLimit
        | SearchIndexError::InvalidSnippet => KnowledgeSearchPortError::CorruptedProjection,
    }
}

fn encode(records: &[SearchDocumentRecord]) -> String {
    let payload = records
        .iter()
        .map(|record| {
            format!(
                "record\t{}\t{}\t{}\t{}",
                hex(record.document_id().as_str()),
                hex(record.title().as_str()),
                hex(record.path().as_str()),
                hex(record.body().as_str())
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let payload = if payload.is_empty() {
        String::new()
    } else {
        format!("{payload}\n")
    };
    format!(
        "{HEADER}\nchecksum\t{:016x}\n{payload}",
        checksum(payload.as_bytes())
    )
}

fn decode(
    content: &str,
    body_policy: DocumentBodyPolicy,
) -> Result<Vec<SearchDocumentRecord>, SearchIndexError> {
    let mut lines = content.lines();
    if lines.next() != Some(HEADER) {
        return Err(SearchIndexError::CorruptedIndex);
    }
    let expected = lines
        .next()
        .and_then(|line| line.strip_prefix("checksum\t"))
        .and_then(|value| u64::from_str_radix(value, 16).ok())
        .ok_or(SearchIndexError::CorruptedIndex)?;
    let remaining = lines.collect::<Vec<_>>();
    let payload = if remaining.is_empty() {
        String::new()
    } else {
        format!("{}\n", remaining.join("\n"))
    };
    if checksum(payload.as_bytes()) != expected {
        return Err(SearchIndexError::CorruptedIndex);
    }
    remaining
        .into_iter()
        .map(|line| {
            let fields = line.split('\t').collect::<Vec<_>>();
            let ["record", id, title, path, body] = fields.as_slice() else {
                return Err(SearchIndexError::CorruptedIndex);
            };
            Ok(SearchDocumentRecord::new(
                DocumentId::new(&unhex(id)?).map_err(|_| SearchIndexError::CorruptedIndex)?,
                DocumentTitle::new(&unhex(title)?).map_err(|_| SearchIndexError::CorruptedIndex)?,
                DocumentPath::new(&unhex(path)?).map_err(|_| SearchIndexError::CorruptedIndex)?,
                DocumentBody::new(&unhex(body)?, body_policy)
                    .map_err(|_| SearchIndexError::CorruptedIndex)?,
            ))
        })
        .collect()
}

fn score_record(record: &SearchDocumentRecord, query: &str) -> u32 {
    let title = record.title().as_str().to_lowercase();
    let path = record.path().as_str().to_lowercase();
    let body = record.body().as_str().to_lowercase();
    (count_matches(&title, query) * 3
        + count_matches(&path, query) * 2
        + count_matches(&body, query)) as u32
}

fn count_matches(value: &str, query: &str) -> usize {
    value.matches(query).count()
}

fn snippet(record: &SearchDocumentRecord, query: &str) -> String {
    record
        .body()
        .as_str()
        .lines()
        .find(|line| line.to_lowercase().contains(query))
        .or_else(|| {
            if record.title().as_str().to_lowercase().contains(query) {
                Some(record.title().as_str())
            } else if record.path().as_str().to_lowercase().contains(query) {
                Some(record.path().as_str())
            } else {
                None
            }
        })
        .unwrap_or_else(|| record.body().as_str())
        .to_string()
}

fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    })
}

fn hex(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn unhex(value: &str) -> Result<String, SearchIndexError> {
    if value.len() % 2 != 0 {
        return Err(SearchIndexError::CorruptedIndex);
    }
    let bytes = value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            std::str::from_utf8(pair)
                .ok()
                .and_then(|text| u8::from_str_radix(text, 16).ok())
                .ok_or(SearchIndexError::CorruptedIndex)
        })
        .collect::<Result<Vec<_>, _>>()?;
    String::from_utf8(bytes).map_err(|_| SearchIndexError::CorruptedIndex)
}
