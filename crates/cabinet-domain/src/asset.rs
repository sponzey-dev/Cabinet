#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetId {
    value: String,
}

impl AssetId {
    pub fn from_sha256_hex(value: &str) -> Result<Self, AssetError> {
        let trimmed = value.trim();
        if trimmed.len() != 64
            || !trimmed
                .chars()
                .all(|character| character.is_ascii_hexdigit())
        {
            return Err(AssetError::InvalidContentHash);
        }
        Ok(Self {
            value: trimmed.to_ascii_lowercase(),
        })
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetFileName {
    value: String,
}

impl AssetFileName {
    pub fn new(value: &str) -> Result<Self, AssetError> {
        let trimmed = value.trim();
        if trimmed.is_empty()
            || trimmed.contains('/')
            || trimmed.contains('\\')
            || trimmed == "."
            || trimmed == ".."
            || trimmed.contains("..")
            || trimmed.chars().any(char::is_control)
        {
            return Err(AssetError::InvalidFileName);
        }
        Ok(Self {
            value: trimmed.to_string(),
        })
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetMediaType {
    value: String,
}

impl AssetMediaType {
    pub fn new(value: &str) -> Result<Self, AssetError> {
        let trimmed = value.trim();
        let mut parts = trimmed.split('/');
        let top_level = parts.next().unwrap_or_default();
        let subtype = parts.next().unwrap_or_default();
        if top_level.is_empty()
            || subtype.is_empty()
            || parts.next().is_some()
            || trimmed.contains(';')
            || trimmed.chars().any(char::is_control)
        {
            return Err(AssetError::InvalidMediaType);
        }
        Ok(Self {
            value: trimmed.to_ascii_lowercase(),
        })
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetMetadata {
    id: AssetId,
    file_name: AssetFileName,
    media_type: AssetMediaType,
    byte_size: u64,
}

impl AssetMetadata {
    pub fn new(
        id: AssetId,
        file_name: AssetFileName,
        media_type: AssetMediaType,
        byte_size: u64,
    ) -> Result<Self, AssetError> {
        if byte_size == 0 {
            return Err(AssetError::InvalidByteSize);
        }
        Ok(Self {
            id,
            file_name,
            media_type,
            byte_size,
        })
    }

    pub fn id(&self) -> &AssetId {
        &self.id
    }

    pub fn file_name(&self) -> &AssetFileName {
        &self.file_name
    }

    pub fn media_type(&self) -> &AssetMediaType {
        &self.media_type
    }

    pub fn byte_size(&self) -> u64 {
        self.byte_size
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetPreviewCapability {
    Image,
    Pdf,
    Text,
    Unsupported,
}
impl AssetPreviewCapability {
    pub fn for_media_type(media_type: &AssetMediaType) -> Self {
        let value = media_type.as_str();
        if value.starts_with("image/") {
            Self::Image
        } else if value == "application/pdf" {
            Self::Pdf
        } else if value.starts_with("text/") || value == "application/json" {
            Self::Text
        } else {
            Self::Unsupported
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetExtractionStatus {
    NotRequested,
    Pending,
    Ready,
    Unsupported,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetCatalogRecord {
    metadata: AssetMetadata,
    version: u32,
    preview: AssetPreviewCapability,
    extraction: AssetExtractionStatus,
    lifecycle: AssetLifecycleState,
}
impl AssetCatalogRecord {
    pub fn new(
        metadata: AssetMetadata,
        version: u32,
        preview: AssetPreviewCapability,
        extraction: AssetExtractionStatus,
    ) -> Result<Self, AssetError> {
        if version == 0 {
            return Err(AssetError::InvalidCatalogVersion);
        }
        if preview != AssetPreviewCapability::for_media_type(metadata.media_type()) {
            return Err(AssetError::IncompatiblePreviewCapability);
        }
        Ok(Self {
            metadata,
            version,
            preview,
            extraction,
            lifecycle: AssetLifecycleState::Registered,
        })
    }
    pub fn metadata(&self) -> &AssetMetadata {
        &self.metadata
    }
    pub fn version(&self) -> u32 {
        self.version
    }
    pub fn preview(&self) -> AssetPreviewCapability {
        self.preview
    }
    pub fn extraction(&self) -> AssetExtractionStatus {
        self.extraction
    }

    pub const fn lifecycle(&self) -> AssetLifecycleState {
        self.lifecycle
    }

    /// Applies one valid lifecycle transition while preserving immutable metadata and version.
    pub fn with_lifecycle(mut self, lifecycle: AssetLifecycleState) -> Result<Self, AssetError> {
        if self.lifecycle == lifecycle {
            return Ok(self);
        }
        let event = match lifecycle {
            AssetLifecycleState::Archived => AssetLifecycleEvent::Archive,
            AssetLifecycleState::Restored => AssetLifecycleEvent::Restore,
            AssetLifecycleState::Missing => AssetLifecycleEvent::MarkMissing,
            AssetLifecycleState::Linked => AssetLifecycleEvent::Link,
            AssetLifecycleState::Unlinked => AssetLifecycleEvent::Unlink,
            AssetLifecycleState::Registered => AssetLifecycleEvent::Register,
        };
        self.lifecycle = transition_asset_lifecycle(self.lifecycle, event)?.next_state;
        Ok(self)
    }
}

pub const MAX_ASSET_IMPORT_HANDLE_LENGTH: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AssetImportHandle {
    value: String,
}

impl AssetImportHandle {
    pub fn new(value: &str) -> Result<Self, AssetImportError> {
        let trimmed = value.trim();
        if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
            return Err(AssetImportError::InvalidHandle);
        }
        if trimmed.len() > MAX_ASSET_IMPORT_HANDLE_LENGTH {
            return Err(AssetImportError::HandleTooLong);
        }
        Ok(Self {
            value: trimmed.to_string(),
        })
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetImportDescriptor {
    handle: AssetImportHandle,
    file_name: AssetFileName,
    media_type: AssetMediaType,
    byte_size: u64,
}

impl AssetImportDescriptor {
    pub fn new(
        handle: AssetImportHandle,
        file_name: &str,
        media_type: &str,
        byte_size: u64,
    ) -> Result<Self, AssetImportError> {
        let file_name = AssetFileName::new(file_name).map_err(AssetImportError::from)?;
        let media_type = AssetMediaType::new(media_type).map_err(AssetImportError::from)?;
        if byte_size == 0 {
            return Err(AssetImportError::InvalidByteSize);
        }
        Ok(Self {
            handle,
            file_name,
            media_type,
            byte_size,
        })
    }

    pub fn handle(&self) -> &AssetImportHandle {
        &self.handle
    }

    pub fn file_name(&self) -> &AssetFileName {
        &self.file_name
    }

    pub fn media_type(&self) -> &AssetMediaType {
        &self.media_type
    }

    pub fn byte_size(&self) -> u64 {
        self.byte_size
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetImportError {
    InvalidHandle,
    HandleTooLong,
    InvalidFileName,
    InvalidMediaType,
    InvalidByteSize,
}

impl From<AssetError> for AssetImportError {
    fn from(error: AssetError) -> Self {
        match error {
            AssetError::InvalidFileName => Self::InvalidFileName,
            AssetError::InvalidMediaType => Self::InvalidMediaType,
            AssetError::InvalidByteSize => Self::InvalidByteSize,
            _ => Self::InvalidHandle,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetReference {
    asset_id: AssetId,
    label: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetAssociation {
    asset_id: AssetId,
    document_id: DocumentId,
    label: String,
}
impl AssetAssociation {
    pub fn new(
        asset_id: AssetId,
        document_id: DocumentId,
        label: &str,
    ) -> Result<Self, AssetError> {
        let label = label.trim();
        if label.is_empty() || label.chars().any(char::is_control) {
            return Err(AssetError::EmptyReferenceLabel);
        }
        Ok(Self {
            asset_id,
            document_id,
            label: label.to_string(),
        })
    }
    pub fn asset_id(&self) -> &AssetId {
        &self.asset_id
    }
    pub fn document_id(&self) -> &DocumentId {
        &self.document_id
    }
    pub fn label(&self) -> &str {
        &self.label
    }
}

impl AssetReference {
    pub fn new(asset_id: AssetId, label: &str) -> Result<Self, AssetError> {
        let trimmed = label.trim();
        if trimmed.is_empty() {
            return Err(AssetError::EmptyReferenceLabel);
        }
        Ok(Self {
            asset_id,
            label: trimmed.to_string(),
        })
    }

    pub fn asset_id(&self) -> &AssetId {
        &self.asset_id
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}

/// Complete counts of current Document and Canvas references to one asset.
///
/// Historical version references are intentionally excluded by the approved deletion policy.
/// Callers must obtain both counts from complete, current-authority reads; query failure and
/// incomplete projection handling belong to the usecase/adapter boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrentAssetReferenceCounts {
    document_references: u64,
    canvas_references: u64,
}

impl CurrentAssetReferenceCounts {
    /// Creates a snapshot from complete current Document and Canvas reference counts.
    pub const fn new(document_references: u64, canvas_references: u64) -> Self {
        Self {
            document_references,
            canvas_references,
        }
    }

    pub const fn document_references(self) -> u64 {
        self.document_references
    }

    pub const fn canvas_references(self) -> u64 {
        self.canvas_references
    }

    /// Allows deletion only when neither current surface references the asset.
    pub const fn allows_original_deletion(self) -> bool {
        self.document_references == 0 && self.canvas_references == 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetLifecycleState {
    Registered,
    Linked,
    Unlinked,
    Archived,
    Restored,
    Missing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetLifecycleEvent {
    Register,
    Link,
    Unlink,
    Archive,
    Restore,
    MarkMissing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetLifecycleTransition {
    pub previous_state: AssetLifecycleState,
    pub event: AssetLifecycleEvent,
    pub next_state: AssetLifecycleState,
}

pub fn transition_asset_lifecycle(
    state: AssetLifecycleState,
    event: AssetLifecycleEvent,
) -> Result<AssetLifecycleTransition, AssetError> {
    let next_state = match (state, event) {
        (AssetLifecycleState::Registered, AssetLifecycleEvent::Register) => {
            AssetLifecycleState::Registered
        }
        (
            AssetLifecycleState::Registered
            | AssetLifecycleState::Unlinked
            | AssetLifecycleState::Restored,
            AssetLifecycleEvent::Link,
        ) => AssetLifecycleState::Linked,
        (AssetLifecycleState::Linked, AssetLifecycleEvent::Unlink) => AssetLifecycleState::Unlinked,
        (
            AssetLifecycleState::Registered
            | AssetLifecycleState::Linked
            | AssetLifecycleState::Unlinked
            | AssetLifecycleState::Restored,
            AssetLifecycleEvent::Archive,
        ) => AssetLifecycleState::Archived,
        (
            AssetLifecycleState::Archived | AssetLifecycleState::Missing,
            AssetLifecycleEvent::Restore,
        ) => AssetLifecycleState::Restored,
        (
            AssetLifecycleState::Registered
            | AssetLifecycleState::Linked
            | AssetLifecycleState::Unlinked
            | AssetLifecycleState::Restored,
            AssetLifecycleEvent::MarkMissing,
        ) => AssetLifecycleState::Missing,
        _ => {
            return Err(AssetError::InvalidLifecycleTransition { state, event });
        }
    };

    Ok(AssetLifecycleTransition {
        previous_state: state,
        event,
        next_state,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetError {
    InvalidContentHash,
    InvalidFileName,
    InvalidMediaType,
    InvalidByteSize,
    InvalidCatalogVersion,
    IncompatiblePreviewCapability,
    EmptyReferenceLabel,
    InvalidLifecycleTransition {
        state: AssetLifecycleState,
        event: AssetLifecycleEvent,
    },
}
use crate::document::DocumentId;
