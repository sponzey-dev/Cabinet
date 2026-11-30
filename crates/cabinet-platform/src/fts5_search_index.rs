use std::{collections::BTreeMap, path::Path, sync::Mutex};

use cabinet_domain::{
    access_context::TrustedAccessContext,
    asset::{
        AssetCatalogRecord, AssetFileName, AssetId, AssetLifecycleState, AssetMediaType,
        AssetMetadata,
    },
    document::{DocumentId, DocumentPath, DocumentTitle},
    tool::ToolScope,
    workspace::WorkspaceId,
};
use cabinet_ports::{
    asset_search_index::{
        AssetSearchError, AssetSearchIndex, AssetSearchPage, AssetSearchProjectionPresenceReader,
        AssetSearchProjectionRecordReader, AssetSearchProjectionWriter, AssetSearchQuery,
        AssetSearchResult,
    },
    knowledge_search::{
        KnowledgeCitationAnchor, KnowledgePresentationTitle, KnowledgeResourceHandle,
        KnowledgeSearchCursor, KnowledgeSearchPage, KnowledgeSearchPort, KnowledgeSearchPortError,
        KnowledgeSearchQuery, KnowledgeSearchResult, KnowledgeSnippet, KnowledgeSourceKind,
        KnowledgeSourceRevision,
    },
    search_index::{
        SearchDocumentRecord, SearchIndex, SearchIndexError, SearchPage, SearchQuery, SearchResult,
    },
};

const MAX_CURSOR_STATES: usize = 256;

/// FTS5 infrastructure adapter; SQLite types and query syntax do not cross this module boundary.
pub struct Fts5SearchIndex {
    connection: rusqlite::Connection,
    workspace_revisions: BTreeMap<String, u64>,
    cursors: Mutex<CursorRegistry>,
}

#[derive(Clone)]
struct SearchRow {
    document: String,
    title: String,
    path: String,
}

struct AssetSearchRow {
    asset: String,
    file_name: String,
    media_type: String,
    byte_size: i64,
}

struct KnowledgeRow {
    source_kind: KnowledgeSourceKind,
    identifier: String,
    title: String,
    snippet_source: String,
    relevance_tier: i64,
}

#[derive(Clone)]
struct CursorState {
    workspace: String,
    query_text: String,
    source_kinds: Vec<KnowledgeSourceKind>,
    revision: KnowledgeSourceRevision,
    last_title: String,
    last_source_kind: KnowledgeSourceKind,
    last_identifier: String,
    last_relevance_tier: i64,
}

struct CursorRegistry {
    next_sequence: u64,
    states: BTreeMap<String, CursorState>,
}

impl CursorRegistry {
    fn issue(
        &mut self,
        state: CursorState,
    ) -> Result<KnowledgeSearchCursor, KnowledgeSearchPortError> {
        if self.states.len() == MAX_CURSOR_STATES {
            let Some(oldest) = self.states.keys().next().cloned() else {
                return Err(KnowledgeSearchPortError::CorruptedProjection);
            };
            self.states.remove(&oldest);
        }
        self.next_sequence = self.next_sequence.wrapping_add(1);
        let value = format!("search:v1:{:016x}", self.next_sequence);
        let cursor = KnowledgeSearchCursor::new(&value)
            .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)?;
        self.states.insert(value, state);
        Ok(cursor)
    }

    fn resolve(&self, cursor: &KnowledgeSearchCursor) -> Option<CursorState> {
        self.states.get(cursor.as_str()).cloned()
    }
}

impl Fts5SearchIndex {
    pub fn list_projected_assets(&self, workspace: &WorkspaceId, limit: usize) -> Result<Vec<AssetId>, AssetSearchError> {
        if limit == 0 { return Err(AssetSearchError::InvalidLimit); }
        let bound = i64::try_from(limit.checked_add(1).ok_or(AssetSearchError::InvalidLimit)?)
            .map_err(|_| AssetSearchError::InvalidLimit)?;
        let mut statement = self.connection.prepare(
            "SELECT f.asset, k.asset FROM asset_search_fts f LEFT JOIN asset_projection_keys k ON k.rowid = f.rowid AND k.workspace = f.workspace WHERE f.workspace = ?1 ORDER BY f.asset LIMIT ?2"
        ).map_err(|_| AssetSearchError::StorageUnavailable)?;
        let mut rows = statement.query(rusqlite::params![workspace.as_str(), bound]).map_err(|_| AssetSearchError::StorageUnavailable)?;
        let mut result = Vec::new();
        while let Some(row) = rows.next().map_err(|_| AssetSearchError::StorageUnavailable)? {
            let raw: String = row.get(0).map_err(|_| AssetSearchError::CorruptedIndex)?;
            let key: Option<String> = row.get(1).map_err(|_| AssetSearchError::CorruptedIndex)?;
            if key.as_deref() != Some(raw.as_str()) || result.len() == limit { return Err(AssetSearchError::CorruptedIndex); }
            let id = AssetId::from_sha256_hex(&raw).map_err(|_| AssetSearchError::CorruptedIndex)?;
            if result.last() == Some(&id) { return Err(AssetSearchError::CorruptedIndex); }
            result.push(id);
        }
        Ok(result)
    }
    /// Bounded, fail-closed enumeration of workspace document projections.
    pub fn list_projected_documents(&self, workspace: &WorkspaceId, limit: usize) -> Result<Vec<DocumentId>, SearchIndexError> {
        if limit == 0 { return Err(SearchIndexError::InvalidLimit); }
        let mut statement = self.connection.prepare(
            "SELECT f.document, k.document FROM search_fts f LEFT JOIN document_projection_keys k ON k.rowid = f.rowid AND k.workspace = f.workspace WHERE f.workspace = ?1 ORDER BY f.document LIMIT ?2"
        ).map_err(|_| SearchIndexError::StorageUnavailable)?;
        let bound = i64::try_from(limit.checked_add(1).ok_or(SearchIndexError::InvalidLimit)?)
            .map_err(|_| SearchIndexError::InvalidLimit)?;
        let mut rows = statement.query(rusqlite::params![workspace.as_str(), bound])
            .map_err(|_| SearchIndexError::StorageUnavailable)?;
        let mut result = Vec::new();
        while let Some(row) = rows.next().map_err(|_| SearchIndexError::StorageUnavailable)? {
            let raw: String = row.get(0).map_err(|_| SearchIndexError::CorruptedIndex)?;
            let key: Option<String> = row.get(1).map_err(|_| SearchIndexError::CorruptedIndex)?;
            if key.as_deref() != Some(raw.as_str()) || result.len() == limit {
                return Err(SearchIndexError::CorruptedIndex);
            }
            let id = DocumentId::new(&raw).map_err(|_| SearchIndexError::CorruptedIndex)?;
            if result.last() == Some(&id) { return Err(SearchIndexError::CorruptedIndex); }
            result.push(id);
        }
        Ok(result)
    }
    /// Exact readback for a canonical document after projection publication.
    pub fn matches_document_projection(
        &self,
        workspace: &WorkspaceId,
        record: &SearchDocumentRecord,
    ) -> Result<bool, SearchIndexError> {
        let tags = record.tags().iter().map(|tag| tag.as_str()).collect::<Vec<_>>().join(" ");
        let (total, matching): (i64, i64) = self.connection.query_row(
            "SELECT COUNT(*), COALESCE(SUM(CASE WHEN f.title = ?3 AND f.path = ?4 AND f.body = ?5 AND f.tags = ?6 THEN 1 ELSE 0 END), 0) FROM document_projection_keys k JOIN search_fts f ON f.rowid = k.rowid WHERE k.workspace = ?1 AND k.document = ?2 AND f.workspace = ?1 AND f.document = ?2",
            rusqlite::params![workspace.as_str(), record.document_id().as_str(), record.title().as_str(), record.path().as_str(), record.body().as_str(), tags],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).map_err(|_| SearchIndexError::StorageUnavailable)?;
        Ok(total == 1 && matching == 1)
    }
    /// Opens a previously admitted initialized index for scoped projection effects.
    /// No schema/backfill and no file creation: the caller must retain exact store/
    /// workspace authority through effects/readback and have completed key readiness.
    /// Recovery/WAL evidence is rejected rather than implicitly repaired by this path.
    pub fn open_initialized_writer(path: &Path) -> Result<Self, SearchIndexError> {
        drop(Self::open_read_only(path)?);
        let connection = rusqlite::Connection::open_with_flags(
            path,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE,
        )
        .map_err(|_| SearchIndexError::StorageUnavailable)?;
        Ok(Self::from_initialized_connection(connection))
    }

    /// Read-only startup readiness check; does not insert missing row locators.
    /// A true result requires whole-store schema/backfill authority before writer use.
    /// This is not a user-facing search or proof of canonical projection freshness.
    pub fn needs_key_backfill(&self) -> Result<bool, SearchIndexError> {
        self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM search_fts f WHERE NOT EXISTS \
             (SELECT 1 FROM document_projection_keys k WHERE k.workspace=f.workspace AND k.document=f.document)) \
             OR EXISTS(SELECT 1 FROM asset_search_fts f WHERE NOT EXISTS \
             (SELECT 1 FROM asset_projection_keys k WHERE k.workspace=f.workspace AND k.asset=f.asset))",
            [], |row| row.get(0),
        ).map_err(|_| SearchIndexError::StorageUnavailable)
    }

    /// Opens an initialized rollback-journal index without DDL, key backfill or writes.
    /// Missing/incomplete files, redirected leaves and journal/WAL recovery evidence
    /// fail closed. A read-only handle cannot be used as a projection writer. Callers
    /// still own app-root admission and synchronization; this is not mutation authority.
    pub fn open_read_only(path: &Path) -> Result<Self, SearchIndexError> {
        use std::io::Read;
        let unavailable = || SearchIndexError::StorageUnavailable;
        let metadata = std::fs::symlink_metadata(path).map_err(|_| unavailable())?;
        if !metadata.is_file() || metadata.file_type().is_symlink() {
            return Err(unavailable());
        }
        let mut header = [0u8; 100];
        std::fs::File::open(path)
            .map_err(|_| unavailable())?
            .read_exact(&mut header)
            .map_err(|_| unavailable())?;
        // A read-only SQLite WAL opener may create shared-memory state. This
        // selected warm path instead refuses modes requiring recovery or sidecars.
        if &header[..16] != b"SQLite format 3\0" || header[18] != 1 || header[19] != 1 {
            return Err(unavailable());
        }
        for suffix in ["-journal", "-wal", "-shm"] {
            let mut sidecar = path.as_os_str().to_os_string();
            sidecar.push(suffix);
            match std::fs::symlink_metadata(std::path::PathBuf::from(sidecar)) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
                _ => return Err(unavailable()),
            }
        }
        let connection =
            rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(|_| unavailable())?;
        for query in [
            "SELECT workspace, document, title, path, body, tags FROM search_fts LIMIT 0",
            "SELECT workspace, asset, file_name, media_type, byte_size FROM asset_search_fts LIMIT 0",
            "SELECT workspace, document, rowid FROM document_projection_keys LIMIT 0",
            "SELECT workspace, asset, rowid FROM asset_projection_keys LIMIT 0",
            "SELECT workspace, source_kind, source_id, resource FROM knowledge_resource_map LIMIT 0",
        ] {
            connection.prepare(query).map_err(|_| unavailable())?;
        }
        Ok(Self::from_initialized_connection(connection))
    }

    /// Opens or initializes the durable local selected-search projection.
    /// Runs schema/backfill writes even for an existing file; the caller must retain
    /// mutation authority. Use `open_read_only` for nonmutating warm queries.
    pub fn open(path: &Path) -> Result<Self, SearchIndexError> {
        let connection =
            rusqlite::Connection::open(path).map_err(|_| SearchIndexError::StorageUnavailable)?;
        Self::from_connection(connection)
    }

    pub fn in_memory() -> Result<Self, SearchIndexError> {
        let connection = rusqlite::Connection::open_in_memory()
            .map_err(|_| SearchIndexError::StorageUnavailable)?;
        Self::from_connection(connection)
    }

    fn from_connection(connection: rusqlite::Connection) -> Result<Self, SearchIndexError> {
        connection
            .execute_batch(
                "CREATE VIRTUAL TABLE IF NOT EXISTS search_fts USING fts5(workspace, document, title, path, body, tags);
                 CREATE VIRTUAL TABLE IF NOT EXISTS asset_search_fts USING fts5(workspace, asset, file_name, media_type, byte_size UNINDEXED);
                 CREATE TABLE IF NOT EXISTS document_projection_keys (workspace TEXT NOT NULL, document TEXT NOT NULL, rowid INTEGER NOT NULL, PRIMARY KEY(workspace, document));
                 CREATE TABLE IF NOT EXISTS asset_projection_keys (workspace TEXT NOT NULL, asset TEXT NOT NULL, rowid INTEGER NOT NULL, PRIMARY KEY(workspace, asset));
                 CREATE TABLE IF NOT EXISTS knowledge_resource_map (workspace TEXT NOT NULL, source_kind TEXT NOT NULL, source_id TEXT NOT NULL, resource TEXT NOT NULL, PRIMARY KEY(workspace, source_kind, source_id), UNIQUE(workspace, resource));",
            )
            .map_err(|_| SearchIndexError::StorageUnavailable)?;
        connection
            .execute(
                "INSERT OR IGNORE INTO asset_projection_keys(workspace, asset, rowid) \
                 SELECT workspace, asset, rowid FROM asset_search_fts",
                [],
            )
            .map_err(|_| SearchIndexError::StorageUnavailable)?;
        connection
            .execute(
                "INSERT OR IGNORE INTO document_projection_keys(workspace, document, rowid) \
                 SELECT workspace, document, rowid FROM search_fts",
                [],
            )
            .map_err(|_| SearchIndexError::StorageUnavailable)?;
        Ok(Self::from_initialized_connection(connection))
    }

    fn from_initialized_connection(connection: rusqlite::Connection) -> Self {
        Self {
            connection,
            workspace_revisions: BTreeMap::new(),
            cursors: Mutex::new(CursorRegistry {
                next_sequence: 0,
                states: BTreeMap::new(),
            }),
        }
    }

    fn increment_revision(&mut self, workspace: &WorkspaceId) {
        let revision = self
            .workspace_revisions
            .entry(workspace.as_str().to_string())
            .or_insert(0);
        *revision = revision.wrapping_add(1);
    }

    pub fn current_source_revision(
        &self,
        workspace: &WorkspaceId,
    ) -> Result<KnowledgeSourceRevision, KnowledgeSearchPortError> {
        let revision = self
            .workspace_revisions
            .get(workspace.as_str())
            .copied()
            .unwrap_or(0)
            .to_string();
        KnowledgeSourceRevision::new(&format!(
            "source-revision:v1:{:x}",
            opaque(&[workspace.as_str(), &revision])
        ))
        .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)
    }

    fn search_rows(
        &self,
        workspace: &WorkspaceId,
        query_text: &str,
        limit: usize,
        after: Option<(&str, &str)>,
    ) -> Result<Vec<SearchRow>, SearchIndexError> {
        let phrase = fts_phrase(query_text);
        let mut statement = match after {
            Some(_) => self.connection.prepare(
                "SELECT document, title, path FROM search_fts \
                 WHERE search_fts MATCH ?1 AND workspace = ?2 \
                 AND ((title COLLATE NOCASE > ?3) \
                 OR (title COLLATE NOCASE = ?3 AND document > ?4)) \
                 ORDER BY title COLLATE NOCASE ASC, document ASC LIMIT ?5",
            ),
            None => self.connection.prepare(
                "SELECT document, title, path FROM search_fts \
                 WHERE search_fts MATCH ?1 AND workspace = ?2 \
                 ORDER BY title COLLATE NOCASE ASC, document ASC LIMIT ?3",
            ),
        }
        .map_err(|_| SearchIndexError::StorageUnavailable)?;
        let rows = match after {
            Some((last_title, last_document)) => statement.query_map(
                rusqlite::params![
                    phrase,
                    workspace.as_str(),
                    last_title,
                    last_document,
                    limit as i64
                ],
                map_search_row,
            ),
            None => statement.query_map(
                rusqlite::params![phrase, workspace.as_str(), limit as i64],
                map_search_row,
            ),
        }
        .map_err(|_| SearchIndexError::StorageUnavailable)?;
        rows.map(|row| row.map_err(|_| SearchIndexError::StorageUnavailable))
            .collect()
    }

    fn search_asset_rows(
        &self,
        workspace: &WorkspaceId,
        query_text: &str,
        limit: usize,
    ) -> Result<Vec<AssetSearchRow>, AssetSearchError> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT asset, file_name, media_type, byte_size FROM asset_search_fts \
                 WHERE asset_search_fts MATCH ?1 AND workspace = ?2 \
                 ORDER BY file_name COLLATE NOCASE ASC, asset ASC LIMIT ?3",
            )
            .map_err(|_| AssetSearchError::StorageUnavailable)?;
        let rows = statement
            .query_map(
                rusqlite::params![fts_phrase(query_text), workspace.as_str(), limit as i64],
                |row| {
                    Ok(AssetSearchRow {
                        asset: row.get(0)?,
                        file_name: row.get(1)?,
                        media_type: row.get(2)?,
                        byte_size: row.get(3)?,
                    })
                },
            )
            .map_err(|_| AssetSearchError::StorageUnavailable)?;
        rows.map(|row| row.map_err(|_| AssetSearchError::StorageUnavailable))
            .collect()
    }

    fn search_knowledge_rows(
        &self,
        workspace: &WorkspaceId,
        query_text: &str,
        source_kinds: &[KnowledgeSourceKind],
        limit: usize,
        after: Option<&CursorState>,
    ) -> Result<Vec<KnowledgeRow>, KnowledgeSearchPortError> {
        let include_documents = source_kinds.contains(&KnowledgeSourceKind::Document);
        let include_assets = source_kinds.contains(&KnowledgeSourceKind::AssetMetadata);
        if include_documents && include_assets {
            return self.search_mixed_knowledge_rows(workspace, query_text, limit, after);
        }
        if include_documents && !include_assets {
            return self.search_document_knowledge_rows(workspace, query_text, limit, after);
        }
        if include_assets {
            return self.search_asset_knowledge_rows(workspace, query_text, limit, after);
        }
        let mut statement = self.connection.prepare(
            "SELECT source_kind, identifier, title, snippet_source FROM (\
             SELECT 'document' AS source_kind, document AS identifier, title, title AS snippet_source FROM search_fts \
             WHERE search_fts MATCH ?1 AND workspace = ?2 AND ?3 = 1 \
             UNION ALL \
             SELECT 'asset_metadata' AS source_kind, asset AS identifier, file_name AS title, file_name AS snippet_source FROM asset_search_fts \
             WHERE asset_search_fts MATCH ?1 AND workspace = ?2 AND ?4 = 1\
             ) WHERE (?5 IS NULL OR title COLLATE NOCASE > ?5 \
             OR (title COLLATE NOCASE = ?5 AND (source_kind > ?6 \
             OR (source_kind = ?6 AND identifier > ?7)))) \
             ORDER BY title COLLATE NOCASE ASC, source_kind ASC, identifier ASC LIMIT ?8",
        ).map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?;
        let (last_title, last_kind, last_identifier) = after
            .map(|state| {
                (
                    Some(state.last_title.as_str()),
                    Some(kind_key(state.last_source_kind)),
                    Some(state.last_identifier.as_str()),
                )
            })
            .unwrap_or((None, None, None));
        let rows = statement
            .query_map(
                rusqlite::params![
                    fts_phrase(query_text),
                    workspace.as_str(),
                    include_documents as i64,
                    include_assets as i64,
                    last_title,
                    last_kind,
                    last_identifier,
                    limit as i64
                ],
                |row| {
                    let source_kind = match row.get::<_, String>(0)?.as_str() {
                        "document" => KnowledgeSourceKind::Document,
                        "asset_metadata" => KnowledgeSourceKind::AssetMetadata,
                        _ => return Err(rusqlite::Error::InvalidQuery),
                    };
                    Ok(KnowledgeRow {
                        source_kind,
                        identifier: row.get(1)?,
                        title: row.get(2)?,
                        snippet_source: row.get(3)?,
                        relevance_tier: 0,
                    })
                },
            )
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?;
        rows.map(|row| row.map_err(|_| KnowledgeSearchPortError::CorruptedProjection))
            .collect()
    }

    /// The document-only v2 path asks FTS5 for its native row order. This avoids materializing
    /// and title-sorting every dense match before a bounded page can be returned.
    fn search_document_knowledge_rows(
        &self,
        workspace: &WorkspaceId,
        query_text: &str,
        limit: usize,
        after: Option<&CursorState>,
    ) -> Result<Vec<KnowledgeRow>, KnowledgeSearchPortError> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT document, title, body, CASE WHEN lower(title) = lower(?3) THEN 0 \
                 WHEN instr(lower(title), lower(?3)) > 0 THEN 1 \
                 WHEN lower(tags) = lower(?3) THEN 2 \
                 WHEN instr(lower(tags), lower(?3)) > 0 THEN 3 ELSE 4 END AS relevance_tier \
                 FROM search_fts \
                 WHERE search_fts MATCH ?1 AND workspace = ?2 \
                 AND (?4 IS NULL OR relevance_tier > ?4 \
                 OR (relevance_tier = ?4 AND (title COLLATE NOCASE > ?5 \
                 OR (title COLLATE NOCASE = ?5 AND document > ?6)))) \
                 ORDER BY relevance_tier ASC, title COLLATE NOCASE ASC, document ASC LIMIT ?7",
            )
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?;
        let (last_tier, last_title, last_document) = after
            .map(|state| {
                (
                    Some(state.last_relevance_tier),
                    state.last_title.as_str(),
                    state.last_identifier.as_str(),
                )
            })
            .unwrap_or((None, "", ""));
        let rows = statement
            .query_map(
                rusqlite::params![
                    fts_phrase(query_text),
                    workspace.as_str(),
                    query_text,
                    last_tier,
                    last_title,
                    last_document,
                    limit as i64,
                ],
                |row| {
                    Ok(KnowledgeRow {
                        identifier: row.get(0)?,
                        title: row.get(1)?,
                        snippet_source: row.get(2)?,
                        relevance_tier: row.get(3)?,
                        source_kind: KnowledgeSourceKind::Document,
                    })
                },
            )
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?;
        rows.map(|row| row.map_err(|_| KnowledgeSearchPortError::CorruptedProjection))
            .collect()
    }

    fn search_asset_knowledge_rows(
        &self,
        workspace: &WorkspaceId,
        query_text: &str,
        limit: usize,
        after: Option<&CursorState>,
    ) -> Result<Vec<KnowledgeRow>, KnowledgeSearchPortError> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT asset, file_name, file_name AS snippet_source, CASE WHEN lower(file_name) = lower(?3) THEN 0 \
                 WHEN instr(lower(file_name), lower(?3)) > 0 THEN 1 ELSE 4 END AS relevance_tier \
                 FROM asset_search_fts \
                 WHERE asset_search_fts MATCH ?1 AND workspace = ?2 \
                 AND (?4 IS NULL OR relevance_tier > ?4 \
                 OR (relevance_tier = ?4 AND (file_name COLLATE NOCASE > ?5 \
                 OR (file_name COLLATE NOCASE = ?5 AND asset > ?6)))) \
                 ORDER BY relevance_tier ASC, file_name COLLATE NOCASE ASC, asset ASC LIMIT ?7",
            )
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?;
        let (last_tier, last_title, last_asset) = after
            .map(|state| {
                (
                    Some(state.last_relevance_tier),
                    state.last_title.as_str(),
                    state.last_identifier.as_str(),
                )
            })
            .unwrap_or((None, "", ""));
        let rows = statement
            .query_map(
                rusqlite::params![
                    fts_phrase(query_text),
                    workspace.as_str(),
                    query_text,
                    last_tier,
                    last_title,
                    last_asset,
                    limit as i64,
                ],
                |row| {
                    Ok(KnowledgeRow {
                        identifier: row.get(0)?,
                        title: row.get(1)?,
                        snippet_source: row.get(2)?,
                        relevance_tier: row.get(3)?,
                        source_kind: KnowledgeSourceKind::AssetMetadata,
                    })
                },
            )
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?;
        rows.map(|row| row.map_err(|_| KnowledgeSearchPortError::CorruptedProjection))
            .collect()
    }

    fn search_mixed_knowledge_rows(
        &self,
        workspace: &WorkspaceId,
        query_text: &str,
        limit: usize,
        after: Option<&CursorState>,
    ) -> Result<Vec<KnowledgeRow>, KnowledgeSearchPortError> {
        let mut statement = self.connection.prepare(
            "SELECT source_kind, identifier, title, snippet_source, relevance_tier FROM (\
             SELECT 'document' AS source_kind, document AS identifier, title, body AS snippet_source, \
               CASE WHEN lower(title) = lower(?3) THEN 0 \
                    WHEN instr(lower(title), lower(?3)) > 0 THEN 1 \
                    WHEN lower(tags) = lower(?3) THEN 2 \
                    WHEN instr(lower(tags), lower(?3)) > 0 THEN 3 ELSE 4 END AS relevance_tier \
             FROM search_fts WHERE search_fts MATCH ?1 AND workspace = ?2 \
             UNION ALL \
             SELECT 'asset_metadata' AS source_kind, asset AS identifier, file_name AS title, file_name AS snippet_source, \
               CASE WHEN lower(file_name) = lower(?3) THEN 0 \
                    WHEN instr(lower(file_name), lower(?3)) > 0 THEN 1 ELSE 4 END AS relevance_tier \
             FROM asset_search_fts WHERE asset_search_fts MATCH ?1 AND workspace = ?2\
             ) WHERE (?4 IS NULL OR relevance_tier > ?4 \
             OR (relevance_tier = ?4 AND (title COLLATE NOCASE > ?5 \
             OR (title COLLATE NOCASE = ?5 AND (source_kind > ?6 \
             OR (source_kind = ?6 AND identifier > ?7)))))) \
             ORDER BY relevance_tier ASC, title COLLATE NOCASE ASC, source_kind ASC, identifier ASC LIMIT ?8",
        ).map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?;
        let (last_tier, last_title, last_kind, last_identifier) = after
            .map(|state| {
                (
                    Some(state.last_relevance_tier),
                    state.last_title.as_str(),
                    kind_key(state.last_source_kind),
                    state.last_identifier.as_str(),
                )
            })
            .unwrap_or((None, "", "", ""));
        let rows = statement
            .query_map(
                rusqlite::params![
                    fts_phrase(query_text),
                    workspace.as_str(),
                    query_text,
                    last_tier,
                    last_title,
                    last_kind,
                    last_identifier,
                    limit as i64,
                ],
                |row| {
                    let source_kind = match row.get::<_, String>(0)?.as_str() {
                        "document" => KnowledgeSourceKind::Document,
                        "asset_metadata" => KnowledgeSourceKind::AssetMetadata,
                        _ => return Err(rusqlite::Error::InvalidQuery),
                    };
                    Ok(KnowledgeRow {
                        source_kind,
                        identifier: row.get(1)?,
                        title: row.get(2)?,
                        snippet_source: row.get(3)?,
                        relevance_tier: row.get(4)?,
                    })
                },
            )
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?;
        rows.map(|row| row.map_err(|_| KnowledgeSearchPortError::CorruptedProjection))
            .collect()
    }

    fn issue_cursor(
        &self,
        state: CursorState,
    ) -> Result<KnowledgeSearchCursor, KnowledgeSearchPortError> {
        self.cursors
            .lock()
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?
            .issue(state)
    }

    fn resolve_cursor(
        &self,
        cursor: &KnowledgeSearchCursor,
    ) -> Result<CursorState, KnowledgeSearchPortError> {
        self.cursors
            .lock()
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?
            .resolve(cursor)
            .ok_or(KnowledgeSearchPortError::IndexStale)
    }

    /// Resolves an opaque local asset result only inside the selected platform adapter.
    pub fn resolve_asset_resource(
        &self,
        workspace: &WorkspaceId,
        resource: &KnowledgeResourceHandle,
    ) -> Result<Option<AssetId>, KnowledgeSearchPortError> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT source_id FROM knowledge_resource_map \
                 WHERE workspace = ?1 AND resource = ?2 AND source_kind = 'asset_metadata'",
            )
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?;
        let mut rows = statement
            .query(rusqlite::params![workspace.as_str(), resource.as_str()])
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?;
        let Some(row) = rows
            .next()
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?
        else {
            return Ok(None);
        };
        AssetId::from_sha256_hex(
            &row.get::<_, String>(0)
                .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)?,
        )
        .map(Some)
        .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)
    }

    /// Resolves an opaque local document result only inside the selected platform adapter.
    pub fn resolve_document_resource(
        &self,
        workspace: &WorkspaceId,
        resource: &KnowledgeResourceHandle,
    ) -> Result<Option<DocumentId>, KnowledgeSearchPortError> {
        let mut statement = self.connection.prepare(
            "SELECT source_id FROM knowledge_resource_map WHERE workspace = ?1 AND resource = ?2 AND source_kind = 'document'",
        ).map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?;
        let mut rows = statement
            .query(rusqlite::params![workspace.as_str(), resource.as_str()])
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?;
        let Some(row) = rows
            .next()
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?
        else {
            return Ok(None);
        };
        DocumentId::new(
            &row.get::<_, String>(0)
                .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)?,
        )
        .map(Some)
        .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)
    }

    /// Returns the selected opaque resource for a current document relation result.
    pub fn resource_for_document(
        &self,
        workspace: &WorkspaceId,
        document: &DocumentId,
    ) -> Result<Option<KnowledgeResourceHandle>, KnowledgeSearchPortError> {
        let mut statement = self.connection.prepare(
            "SELECT resource FROM knowledge_resource_map WHERE workspace = ?1 AND source_kind = 'document' AND source_id = ?2",
        ).map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?;
        let mut rows = statement
            .query(rusqlite::params![workspace.as_str(), document.as_str()])
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?;
        let Some(row) = rows
            .next()
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?
        else {
            return Ok(None);
        };
        KnowledgeResourceHandle::new(
            &row.get::<_, String>(0)
                .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)?,
        )
        .map(Some)
        .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)
    }

    /// Returns the selected opaque resource for a current asset metadata result.
    pub fn resource_for_asset(
        &self,
        workspace: &WorkspaceId,
        asset: &AssetId,
    ) -> Result<Option<KnowledgeResourceHandle>, KnowledgeSearchPortError> {
        let mut statement = self.connection.prepare(
            "SELECT resource FROM knowledge_resource_map WHERE workspace = ?1 AND source_kind = 'asset_metadata' AND source_id = ?2",
        ).map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?;
        let mut rows = statement
            .query(rusqlite::params![workspace.as_str(), asset.as_str()])
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?;
        let Some(row) = rows
            .next()
            .map_err(|_| KnowledgeSearchPortError::StorageUnavailable)?
        else {
            return Ok(None);
        };
        KnowledgeResourceHandle::new(
            &row.get::<_, String>(0)
                .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)?,
        )
        .map(Some)
        .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)
    }

    fn upsert_resource(
        &self,
        workspace: &WorkspaceId,
        source_kind: KnowledgeSourceKind,
        source_id: &str,
    ) -> Result<(), SearchIndexError> {
        let resource = resource_handle(workspace, source_kind, source_id)?;
        self.connection
            .execute(
                "INSERT INTO knowledge_resource_map(workspace, source_kind, source_id, resource) \
                 VALUES (?1, ?2, ?3, ?4) ON CONFLICT(workspace, source_kind, source_id) \
                 DO UPDATE SET resource = excluded.resource",
                rusqlite::params![
                    workspace.as_str(),
                    kind_key(source_kind),
                    source_id,
                    resource.as_str()
                ],
            )
            .map_err(|_| SearchIndexError::StorageUnavailable)?;
        Ok(())
    }

    fn delete_resource(
        &self,
        workspace: &WorkspaceId,
        source_kind: KnowledgeSourceKind,
        source_id: &str,
    ) -> Result<(), SearchIndexError> {
        self.connection
            .execute(
                "DELETE FROM knowledge_resource_map WHERE workspace = ?1 AND source_kind = ?2 AND source_id = ?3",
                rusqlite::params![workspace.as_str(), kind_key(source_kind), source_id],
            )
            .map_err(|_| SearchIndexError::StorageUnavailable)?;
        Ok(())
    }

    fn delete_document_projection(
        &self,
        workspace: &WorkspaceId,
        document: &DocumentId,
    ) -> Result<(), SearchIndexError> {
        self.connection
            .execute(
                "DELETE FROM search_fts WHERE rowid = (SELECT rowid FROM document_projection_keys WHERE workspace = ?1 AND document = ?2)",
                rusqlite::params![workspace.as_str(), document.as_str()],
            )
            .map_err(|_| SearchIndexError::StorageUnavailable)?;
        self.connection
            .execute(
                "DELETE FROM document_projection_keys WHERE workspace = ?1 AND document = ?2",
                rusqlite::params![workspace.as_str(), document.as_str()],
            )
            .map_err(|_| SearchIndexError::StorageUnavailable)?;
        Ok(())
    }

    fn delete_asset_projection_row(
        &self,
        workspace: &WorkspaceId,
        asset: &AssetId,
    ) -> Result<(), AssetSearchError> {
        self.connection
            .execute(
                "DELETE FROM asset_search_fts WHERE rowid = (SELECT rowid FROM asset_projection_keys WHERE workspace = ?1 AND asset = ?2) AND workspace = ?1 AND asset = ?2",
                rusqlite::params![workspace.as_str(), asset.as_str()],
            )
            .map_err(|_| AssetSearchError::StorageUnavailable)?;
        self.connection
            .execute(
                "DELETE FROM asset_projection_keys WHERE workspace = ?1 AND asset = ?2",
                rusqlite::params![workspace.as_str(), asset.as_str()],
            )
            .map_err(|_| AssetSearchError::StorageUnavailable)?;
        Ok(())
    }

    /// Batches a current-document projection rebuild into one SQLite transaction and revision.
    /// The caller still owns canonical records and durable work ordering.
    pub fn upsert_documents(
        &mut self,
        workspace: &WorkspaceId,
        records: &[SearchDocumentRecord],
    ) -> Result<(), SearchIndexError> {
        if records.is_empty() {
            return Ok(());
        }
        let transaction = self
            .connection
            .transaction()
            .map_err(|_| SearchIndexError::StorageUnavailable)?;
        for record in records {
            transaction
                .execute(
                    "DELETE FROM search_fts WHERE rowid = (SELECT rowid FROM document_projection_keys WHERE workspace = ?1 AND document = ?2)",
                    rusqlite::params![workspace.as_str(), record.document_id().as_str()],
                )
                .map_err(|_| SearchIndexError::StorageUnavailable)?;
            transaction
                .execute(
                    "DELETE FROM document_projection_keys WHERE workspace = ?1 AND document = ?2",
                    rusqlite::params![workspace.as_str(), record.document_id().as_str()],
                )
                .map_err(|_| SearchIndexError::StorageUnavailable)?;
            transaction
                .execute(
                    "INSERT INTO search_fts(workspace, document, title, path, body, tags) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    rusqlite::params![
                        workspace.as_str(),
                        record.document_id().as_str(),
                        record.title().as_str(),
                        record.path().as_str(),
                        record.body().as_str(),
                        record
                            .tags()
                            .iter()
                            .map(|tag| tag.as_str())
                            .collect::<Vec<_>>()
                            .join(" ")
                    ],
                )
                .map_err(|_| SearchIndexError::StorageUnavailable)?;
            let rowid = transaction.last_insert_rowid();
            transaction
                .execute(
                    "INSERT INTO document_projection_keys(workspace, document, rowid) VALUES (?1, ?2, ?3)",
                    rusqlite::params![workspace.as_str(), record.document_id().as_str(), rowid],
                )
                .map_err(|_| SearchIndexError::StorageUnavailable)?;
            let resource = resource_handle(
                workspace,
                KnowledgeSourceKind::Document,
                record.document_id().as_str(),
            )?;
            transaction
                .execute(
                    "INSERT INTO knowledge_resource_map(workspace, source_kind, source_id, resource) \
                     VALUES (?1, ?2, ?3, ?4) ON CONFLICT(workspace, source_kind, source_id) \
                     DO UPDATE SET resource = excluded.resource",
                    rusqlite::params![
                        workspace.as_str(),
                        kind_key(KnowledgeSourceKind::Document),
                        record.document_id().as_str(),
                        resource.as_str()
                    ],
                )
                .map_err(|_| SearchIndexError::StorageUnavailable)?;
        }
        transaction
            .commit()
            .map_err(|_| SearchIndexError::StorageUnavailable)?;
        self.increment_revision(workspace);
        Ok(())
    }

    /// Batches active asset metadata projection records into one transaction and source revision.
    pub fn upsert_asset_projections(
        &mut self,
        workspace: &WorkspaceId,
        records: &[AssetCatalogRecord],
    ) -> Result<(), AssetSearchError> {
        if records.is_empty() {
            return Ok(());
        }
        let transaction = self
            .connection
            .transaction()
            .map_err(|_| AssetSearchError::StorageUnavailable)?;
        for record in records {
            transaction.execute(
                "DELETE FROM asset_search_fts WHERE rowid = (SELECT rowid FROM asset_projection_keys WHERE workspace = ?1 AND asset = ?2)",
                rusqlite::params![workspace.as_str(), record.metadata().id().as_str()],
            ).map_err(|_| AssetSearchError::StorageUnavailable)?;
            transaction
                .execute(
                    "DELETE FROM asset_projection_keys WHERE workspace = ?1 AND asset = ?2",
                    rusqlite::params![workspace.as_str(), record.metadata().id().as_str()],
                )
                .map_err(|_| AssetSearchError::StorageUnavailable)?;
            if matches!(
                record.lifecycle(),
                AssetLifecycleState::Archived | AssetLifecycleState::Missing
            ) {
                transaction
                    .execute(
                        "DELETE FROM knowledge_resource_map WHERE workspace = ?1 AND source_kind = ?2 AND source_id = ?3",
                        rusqlite::params![
                            workspace.as_str(),
                            kind_key(KnowledgeSourceKind::AssetMetadata),
                            record.metadata().id().as_str(),
                        ],
                    )
                    .map_err(|_| AssetSearchError::StorageUnavailable)?;
                continue;
            }
            transaction.execute(
                    "INSERT INTO asset_search_fts(workspace, asset, file_name, media_type, byte_size) VALUES (?1, ?2, ?3, ?4, ?5)",
                    rusqlite::params![workspace.as_str(), record.metadata().id().as_str(), record.metadata().file_name().as_str(), record.metadata().media_type().as_str(), record.metadata().byte_size() as i64],
                ).map_err(|_| AssetSearchError::StorageUnavailable)?;
            let rowid = transaction.last_insert_rowid();
            transaction.execute(
                    "INSERT INTO asset_projection_keys(workspace, asset, rowid) VALUES (?1, ?2, ?3)",
                    rusqlite::params![workspace.as_str(), record.metadata().id().as_str(), rowid],
                ).map_err(|_| AssetSearchError::StorageUnavailable)?;
            let resource = resource_handle(
                workspace,
                KnowledgeSourceKind::AssetMetadata,
                record.metadata().id().as_str(),
            )
            .map_err(map_search_to_asset_error)?;
            transaction.execute(
                    "INSERT INTO knowledge_resource_map(workspace, source_kind, source_id, resource) VALUES (?1, ?2, ?3, ?4) ON CONFLICT(workspace, source_kind, source_id) DO UPDATE SET resource = excluded.resource",
                    rusqlite::params![workspace.as_str(), kind_key(KnowledgeSourceKind::AssetMetadata), record.metadata().id().as_str(), resource.as_str()],
                ).map_err(|_| AssetSearchError::StorageUnavailable)?;
        }
        transaction
            .commit()
            .map_err(|_| AssetSearchError::StorageUnavailable)?;
        self.increment_revision(workspace);
        Ok(())
    }
}

impl SearchIndex for Fts5SearchIndex {
    fn upsert_document(
        &mut self,
        workspace: &WorkspaceId,
        record: SearchDocumentRecord,
    ) -> Result<(), SearchIndexError> {
        self.delete_document_projection(workspace, record.document_id())?;
        self.connection
            .execute(
                "INSERT INTO search_fts(workspace, document, title, path, body, tags) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                rusqlite::params![
                    workspace.as_str(),
                    record.document_id().as_str(),
                    record.title().as_str(),
                    record.path().as_str(),
                    record.body().as_str(),
                    record
                        .tags()
                        .iter()
                        .map(|tag| tag.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                ],
            )
            .map_err(|_| SearchIndexError::StorageUnavailable)?;
        let rowid = self.connection.last_insert_rowid();
        self.connection
            .execute(
                "INSERT INTO document_projection_keys(workspace, document, rowid) VALUES (?1, ?2, ?3)",
                rusqlite::params![workspace.as_str(), record.document_id().as_str(), rowid],
            )
            .map_err(|_| SearchIndexError::StorageUnavailable)?;
        self.upsert_resource(
            workspace,
            KnowledgeSourceKind::Document,
            record.document_id().as_str(),
        )?;
        self.increment_revision(workspace);
        Ok(())
    }

    fn delete_document(
        &mut self,
        workspace: &WorkspaceId,
        document: &DocumentId,
    ) -> Result<(), SearchIndexError> {
        self.delete_document_projection(workspace, document)?;
        self.delete_resource(workspace, KnowledgeSourceKind::Document, document.as_str())?;
        self.increment_revision(workspace);
        Ok(())
    }

    fn search(
        &self,
        workspace: &WorkspaceId,
        query: SearchQuery,
    ) -> Result<SearchPage, SearchIndexError> {
        let rows = self.search_rows(workspace, query.text(), query.limit(), None)?;
        let results = rows
            .into_iter()
            .map(|row| {
                SearchResult::new(
                    DocumentId::new(&row.document).map_err(|_| SearchIndexError::CorruptedIndex)?,
                    DocumentTitle::new(&row.title).map_err(|_| SearchIndexError::CorruptedIndex)?,
                    DocumentPath::new(&row.path).map_err(|_| SearchIndexError::CorruptedIndex)?,
                    &row.title,
                    1,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(SearchPage::new(results))
    }
}

impl AssetSearchProjectionPresenceReader for Fts5SearchIndex {
    /// Exact target readback checks the FTS row, keyed locator and public resource mapping.
    /// Any residual component is presence; a broken/unreadable component is an error, never
    /// absence. Text MATCH/ranking, metadata catalog and archived filters are not involved.
    fn contains_asset_projection(
        &self,
        workspace: &WorkspaceId,
        asset: &AssetId,
    ) -> Result<bool, AssetSearchError> {
        self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM asset_projection_keys WHERE workspace=?1 AND asset=?2) \
             OR EXISTS(SELECT 1 FROM knowledge_resource_map WHERE workspace=?1 AND source_kind='asset_metadata' AND source_id=?2) \
             OR EXISTS(SELECT 1 FROM asset_search_fts WHERE workspace=?1 AND asset=?2)",
            rusqlite::params![workspace.as_str(), asset.as_str()],
            |row| row.get::<_, bool>(0),
        ).map_err(|_| AssetSearchError::StorageUnavailable)
    }
}

impl AssetSearchProjectionRecordReader for Fts5SearchIndex {
    fn read_asset_projection(
        &self,
        workspace: &WorkspaceId,
        asset: &AssetId,
    ) -> Result<Option<AssetMetadata>, AssetSearchError> {
        let resource = resource_handle(
            workspace,
            KnowledgeSourceKind::AssetMetadata,
            asset.as_str(),
        )
        .map_err(map_search_to_asset_error)?;
        let counts: (i64, i64, i64, i64) = self.connection.query_row(
            "SELECT (SELECT COUNT(*) FROM asset_search_fts WHERE workspace=?1 AND asset=?2), \
             (SELECT COUNT(*) FROM asset_projection_keys WHERE workspace=?1 AND asset=?2), \
             (SELECT COUNT(*) FROM knowledge_resource_map WHERE workspace=?1 AND source_kind='asset_metadata' AND source_id=?2), \
             (SELECT COUNT(*) FROM asset_search_fts f JOIN asset_projection_keys k ON k.rowid=f.rowid AND k.workspace=f.workspace AND k.asset=f.asset \
              JOIN knowledge_resource_map m ON m.workspace=f.workspace AND m.source_id=f.asset AND m.source_kind='asset_metadata' AND m.resource=?3 \
              WHERE f.workspace=?1 AND f.asset=?2)",
            rusqlite::params![workspace.as_str(), asset.as_str(), resource.as_str()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        ).map_err(|_| AssetSearchError::StorageUnavailable)?;
        if counts == (0, 0, 0, 0) {
            return Ok(None);
        }
        if counts != (1, 1, 1, 1) {
            return Err(AssetSearchError::CorruptedIndex);
        }
        let (name, media, size): (Option<String>, Option<String>, i64) = self.connection.query_row(
            "SELECT CASE WHEN length(CAST(file_name AS BLOB))<=65536 THEN file_name ELSE NULL END, \
             CASE WHEN length(CAST(media_type AS BLOB))<=65536 THEN media_type ELSE NULL END, byte_size \
             FROM asset_search_fts WHERE workspace=?1 AND asset=?2",
            rusqlite::params![workspace.as_str(), asset.as_str()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        ).map_err(|_| AssetSearchError::CorruptedIndex)?;
        let name = name.ok_or(AssetSearchError::CorruptedIndex)?;
        let media = media.ok_or(AssetSearchError::CorruptedIndex)?;
        let record = AssetMetadata::new(
            asset.clone(),
            AssetFileName::new(&name).map_err(|_| AssetSearchError::CorruptedIndex)?,
            AssetMediaType::new(&media).map_err(|_| AssetSearchError::CorruptedIndex)?,
            u64::try_from(size).map_err(|_| AssetSearchError::CorruptedIndex)?,
        )
        .map_err(|_| AssetSearchError::CorruptedIndex)?;
        if record.file_name().as_str() != name || record.media_type().as_str() != media {
            return Err(AssetSearchError::CorruptedIndex);
        }
        Ok(Some(record))
    }
}

impl AssetSearchProjectionWriter for Fts5SearchIndex {
    fn upsert_asset_projection(
        &mut self,
        workspace: &WorkspaceId,
        record: AssetCatalogRecord,
    ) -> Result<(), AssetSearchError> {
        if matches!(
            record.lifecycle(),
            AssetLifecycleState::Archived | AssetLifecycleState::Missing
        ) {
            return self.delete_asset_projection(workspace, record.metadata().id());
        }
        self.delete_asset_projection_row(workspace, record.metadata().id())?;
        self.connection
            .execute(
                "INSERT INTO asset_search_fts(workspace, asset, file_name, media_type, byte_size) \
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                rusqlite::params![
                    workspace.as_str(),
                    record.metadata().id().as_str(),
                    record.metadata().file_name().as_str(),
                    record.metadata().media_type().as_str(),
                    record.metadata().byte_size() as i64,
                ],
            )
            .map_err(|_| AssetSearchError::StorageUnavailable)?;
        let rowid = self.connection.last_insert_rowid();
        self.connection
            .execute(
                "INSERT INTO asset_projection_keys(workspace, asset, rowid) VALUES (?1, ?2, ?3)",
                rusqlite::params![workspace.as_str(), record.metadata().id().as_str(), rowid],
            )
            .map_err(|_| AssetSearchError::StorageUnavailable)?;
        self.upsert_resource(
            workspace,
            KnowledgeSourceKind::AssetMetadata,
            record.metadata().id().as_str(),
        )
        .map_err(map_search_to_asset_error)?;
        self.increment_revision(workspace);
        Ok(())
    }

    fn delete_asset_projection(
        &mut self,
        workspace: &WorkspaceId,
        asset_id: &AssetId,
    ) -> Result<(), AssetSearchError> {
        self.delete_asset_projection_row(workspace, asset_id)?;
        // A missing/mismatched locator or duplicate row must not leave a searchable orphan.
        // Keep ordinary upserts on their keyed fast path; complete cleanup is delete-only.
        self.connection
            .execute(
                "DELETE FROM asset_search_fts WHERE workspace = ?1 AND asset = ?2",
                rusqlite::params![workspace.as_str(), asset_id.as_str()],
            )
            .map_err(|_| AssetSearchError::StorageUnavailable)?;
        self.delete_resource(
            workspace,
            KnowledgeSourceKind::AssetMetadata,
            asset_id.as_str(),
        )
        .map_err(map_search_to_asset_error)?;
        self.increment_revision(workspace);
        Ok(())
    }
}

impl AssetSearchIndex for Fts5SearchIndex {
    fn search_assets(
        &self,
        workspace: &WorkspaceId,
        query: AssetSearchQuery,
    ) -> Result<AssetSearchPage, AssetSearchError> {
        let rows = self.search_asset_rows(workspace, query.text(), query.limit())?;
        let results = rows
            .into_iter()
            .map(|row| {
                AssetSearchResult::new(
                    AssetId::from_sha256_hex(&row.asset)
                        .map_err(|_| AssetSearchError::CorruptedIndex)?,
                    AssetFileName::new(&row.file_name)
                        .map_err(|_| AssetSearchError::CorruptedIndex)?,
                    AssetMediaType::new(&row.media_type)
                        .map_err(|_| AssetSearchError::CorruptedIndex)?,
                    u64::try_from(row.byte_size).map_err(|_| AssetSearchError::CorruptedIndex)?,
                    1,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(AssetSearchPage::new(results))
    }
}

impl KnowledgeSearchPort for Fts5SearchIndex {
    fn search_current(
        &self,
        context: &TrustedAccessContext,
        query: KnowledgeSearchQuery,
    ) -> Result<KnowledgeSearchPage, KnowledgeSearchPortError> {
        if !context.allows(ToolScope::Search) {
            return Err(KnowledgeSearchPortError::AccessDenied);
        }
        let revision = self.current_source_revision(context.workspace())?;
        let after = query
            .cursor()
            .map(|cursor| self.resolve_cursor(cursor))
            .transpose()?;
        if let Some(state) = &after {
            if state.workspace != context.workspace().as_str()
                || state.query_text != query.text()
                || state.source_kinds != query.source_kinds()
                || state.revision != revision
            {
                return Err(KnowledgeSearchPortError::IndexStale);
            }
        }
        let rows = self.search_knowledge_rows(
            context.workspace(),
            query.text(),
            query.source_kinds(),
            query.limit() + 1,
            after.as_ref(),
        )?;
        let has_more = rows.len() > query.limit();
        let visible_rows = rows.into_iter().take(query.limit()).collect::<Vec<_>>();
        let next_cursor = if has_more {
            let last = visible_rows
                .last()
                .ok_or(KnowledgeSearchPortError::CorruptedProjection)?;
            Some(self.issue_cursor(CursorState {
                workspace: context.workspace().as_str().to_string(),
                query_text: query.text().to_string(),
                source_kinds: query.source_kinds().to_vec(),
                revision: revision.clone(),
                last_title: last.title.clone(),
                last_source_kind: last.source_kind,
                last_identifier: last.identifier.clone(),
                last_relevance_tier: last.relevance_tier,
            })?)
        } else {
            None
        };
        let results = visible_rows
            .iter()
            .map(|row| knowledge_result(context.workspace(), row, &revision, query.text()))
            .collect::<Result<Vec<_>, _>>()?;
        KnowledgeSearchPage::new(results, revision, next_cursor)
            .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)
    }
}

fn map_search_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<SearchRow> {
    Ok(SearchRow {
        document: row.get(0)?,
        title: row.get(1)?,
        path: row.get(2)?,
    })
}

fn knowledge_result(
    workspace: &WorkspaceId,
    row: &KnowledgeRow,
    revision: &KnowledgeSourceRevision,
    query_text: &str,
) -> Result<KnowledgeSearchResult, KnowledgeSearchPortError> {
    let resource = resource_handle(workspace, row.source_kind, &row.identifier)
        .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)?;
    let citation = KnowledgeCitationAnchor::new(&format!(
        "citation:v1:{:x}",
        opaque(&[resource.as_str(), revision.as_str(), query_text])
    ))
    .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)?;
    Ok(KnowledgeSearchResult::new(
        resource,
        KnowledgePresentationTitle::new(&row.title)
            .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)?,
        KnowledgeSnippet::new(&bounded_plain_snippet(row, query_text))
            .map_err(|_| KnowledgeSearchPortError::CorruptedProjection)?,
        citation,
        revision.clone(),
        row.source_kind,
    ))
}

fn bounded_plain_snippet(row: &KnowledgeRow, query_text: &str) -> String {
    if row.source_kind != KnowledgeSourceKind::Document {
        return row.title.clone();
    }
    let normalized_query = query_text.to_lowercase();
    let context = row
        .snippet_source
        .lines()
        .find(|line| line.to_lowercase().contains(&normalized_query))
        .unwrap_or(row.snippet_source.as_str());
    let link_labels = markdown_links_to_labels(context);
    let plain = link_labels
        .chars()
        .map(|character| match character {
            '#' | '*' | '_' | '`' | '[' | ']' | '(' | ')' => ' ',
            _ => character,
        })
        .collect::<String>();
    let collapsed = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    bounded_context_window(&collapsed, &normalized_query)
}

fn markdown_links_to_labels(value: &str) -> String {
    let characters = value.chars().collect::<Vec<_>>();
    let mut output = String::new();
    let mut index = 0;
    while index < characters.len() {
        if characters[index] == '[' {
            if let Some(label_end) = characters[index + 1..]
                .iter()
                .position(|character| *character == ']')
                .map(|offset| index + offset + 1)
            {
                if characters.get(label_end + 1) == Some(&'(') {
                    if let Some(target_end) = characters[label_end + 2..]
                        .iter()
                        .position(|character| *character == ')')
                        .map(|offset| label_end + offset + 2)
                    {
                        output.extend(characters[index + 1..label_end].iter());
                        index = target_end + 1;
                        continue;
                    }
                }
            }
        }
        output.push(characters[index]);
        index += 1;
    }
    output
}

fn bounded_context_window(value: &str, normalized_query: &str) -> String {
    const MAX_CHARS: usize = 240;
    let characters = value.chars().collect::<Vec<_>>();
    if characters.len() <= MAX_CHARS {
        return value.to_string();
    }
    let match_start = value
        .to_lowercase()
        .find(normalized_query)
        .and_then(|byte_index| value.get(..byte_index))
        .map(|prefix| prefix.chars().count())
        .unwrap_or(0);
    let start = match_start.saturating_sub(MAX_CHARS / 3);
    let end = (start + MAX_CHARS.saturating_sub(2)).min(characters.len());
    let mut bounded = String::new();
    if start > 0 {
        bounded.push('…');
    }
    bounded.extend(characters[start..end].iter());
    if end < characters.len() {
        bounded.push('…');
    }
    bounded
}

const fn kind_key(kind: KnowledgeSourceKind) -> &'static str {
    match kind {
        KnowledgeSourceKind::Document => "document",
        KnowledgeSourceKind::AssetMetadata => "asset_metadata",
    }
}

fn resource_handle(
    workspace: &WorkspaceId,
    source_kind: KnowledgeSourceKind,
    source_id: &str,
) -> Result<KnowledgeResourceHandle, SearchIndexError> {
    KnowledgeResourceHandle::new(&format!(
        "resource:v1:{:x}",
        opaque(&[workspace.as_str(), kind_key(source_kind), source_id])
    ))
    .map_err(|_| SearchIndexError::CorruptedIndex)
}

const fn map_search_to_asset_error(error: SearchIndexError) -> AssetSearchError {
    match error {
        SearchIndexError::StorageUnavailable => AssetSearchError::StorageUnavailable,
        SearchIndexError::InvalidQuery
        | SearchIndexError::InvalidLimit
        | SearchIndexError::InvalidSnippet
        | SearchIndexError::CorruptedIndex => AssetSearchError::CorruptedIndex,
    }
}

fn fts_phrase(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

fn opaque(parts: &[&str]) -> u64 {
    parts.iter().fold(0xcbf29ce484222325_u64, |hash, part| {
        part.as_bytes().iter().fold(hash, |value, byte| {
            (value ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
        })
    })
}
