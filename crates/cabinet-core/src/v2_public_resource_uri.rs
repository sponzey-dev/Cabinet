//! Shared typed v2 public resource URI contract for external protocol adapters.

use crate::public_knowledge_schema::PublicKnowledgeSchema;
use cabinet_ports::knowledge_search::KnowledgeResourceHandle;

const MAX_V2_PUBLIC_RESOURCE_URI_LENGTH: usize = 640;

/// Public resource categories with distinct v2 URI paths.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2PublicResourceKind {
    Document,
    Asset,
}

impl V2PublicResourceKind {
    const fn path_segment(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Asset => "asset",
        }
    }

    fn from_path_segment(value: &str) -> Result<Self, V2PublicResourceUriError> {
        match value {
            "document" => Ok(Self::Document),
            "asset" => Ok(Self::Asset),
            _ => Err(V2PublicResourceUriError::InvalidUri),
        }
    }
}

/// A versioned public URI that does not include the trusted opaque handle verbatim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2PublicResourceUri {
    value: String,
}

impl V2PublicResourceUri {
    pub fn from_handle(kind: V2PublicResourceKind, handle: &KnowledgeResourceHandle) -> Self {
        let prefix = PublicKnowledgeSchema::v2()
            .resource_uri_prefix()
            .expect("v2 public resource URI prefix is fixed");
        Self {
            value: format!(
                "{prefix}{}/{}",
                kind.path_segment(),
                hex_encode(handle.as_str())
            ),
        }
    }

    pub fn parse(value: &str) -> Result<Self, V2PublicResourceUriError> {
        let value = value.trim();
        if value.is_empty() || value.len() > MAX_V2_PUBLIC_RESOURCE_URI_LENGTH {
            return Err(V2PublicResourceUriError::InvalidUri);
        }
        let prefix = PublicKnowledgeSchema::v2()
            .resource_uri_prefix()
            .expect("v2 public resource URI prefix is fixed");
        let suffix = value
            .strip_prefix(prefix)
            .ok_or(V2PublicResourceUriError::InvalidUri)?;
        let (kind, payload) = suffix
            .split_once('/')
            .ok_or(V2PublicResourceUriError::InvalidUri)?;
        V2PublicResourceKind::from_path_segment(kind)?;
        decode_handle(payload)?;
        Ok(Self {
            value: value.to_string(),
        })
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }

    pub fn decode_for(
        &self,
        expected_kind: V2PublicResourceKind,
    ) -> Result<KnowledgeResourceHandle, V2PublicResourceUriError> {
        let prefix = PublicKnowledgeSchema::v2()
            .resource_uri_prefix()
            .expect("v2 public resource URI prefix is fixed");
        let suffix = self
            .value
            .strip_prefix(prefix)
            .ok_or(V2PublicResourceUriError::InvalidUri)?;
        let (kind, payload) = suffix
            .split_once('/')
            .ok_or(V2PublicResourceUriError::InvalidUri)?;
        if V2PublicResourceKind::from_path_segment(kind)? != expected_kind {
            return Err(V2PublicResourceUriError::WrongKind);
        }
        decode_handle(payload)
    }
}

/// Stable public URI validation failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2PublicResourceUriError {
    InvalidUri,
    WrongKind,
}

fn decode_handle(payload: &str) -> Result<KnowledgeResourceHandle, V2PublicResourceUriError> {
    if payload.is_empty() || payload.len() % 2 != 0 || payload.len() > 512 {
        return Err(V2PublicResourceUriError::InvalidUri);
    }
    let bytes = payload
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let high = hex_value(pair[0])?;
            let low = hex_value(pair[1])?;
            Some((high << 4) | low)
        })
        .collect::<Option<Vec<_>>>()
        .ok_or(V2PublicResourceUriError::InvalidUri)?;
    let value = String::from_utf8(bytes).map_err(|_| V2PublicResourceUriError::InvalidUri)?;
    KnowledgeResourceHandle::new(&value).map_err(|_| V2PublicResourceUriError::InvalidUri)
}

fn hex_encode(value: &str) -> String {
    value
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn hex_value(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        _ => None,
    }
}
