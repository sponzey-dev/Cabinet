use cabinet_usecases::authoritative_global_graph::{
    GlobalGraphContinuation, GlobalGraphContinuationState,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const TOKEN_SCHEMA: &str = "v1";
const TOKEN_MAX_BYTES: usize = 16_384;
const PAYLOAD_MAX_BYTES: usize = 8_000;

#[derive(Debug, Clone, Copy, Default)]
pub struct GlobalGraphContinuationTokenCodec;

impl GlobalGraphContinuationTokenCodec {
    pub const fn new() -> Self {
        Self
    }

    pub fn encode(
        &self,
        continuation: &GlobalGraphContinuation,
    ) -> Result<String, GlobalGraphContinuationTokenError> {
        let state = continuation.export_state();
        let payload = ContinuationPayload {
            workspace_id: state.workspace_id().to_string(),
            source_revision: state.source_revision().to_string(),
            snapshot_identity: state.snapshot_identity().to_string(),
            document_cursor: state.document_cursor().map(str::to_string),
            relation_cursor: state.relation_cursor().map(str::to_string),
            documents_exhausted: state.documents_exhausted(),
            relations_exhausted: state.relations_exhausted(),
        };
        let bytes = serde_json::to_vec(&payload)
            .map_err(|_| GlobalGraphContinuationTokenError::InvalidState)?;
        if bytes.len() > PAYLOAD_MAX_BYTES {
            return Err(GlobalGraphContinuationTokenError::InvalidState);
        }
        let encoded = hex_encode(&bytes);
        let checksum = hex_encode(&Sha256::digest(&bytes));
        let token = format!("{TOKEN_SCHEMA}.{encoded}.{checksum}");
        if token.len() > TOKEN_MAX_BYTES {
            return Err(GlobalGraphContinuationTokenError::InvalidState);
        }
        Ok(token)
    }

    pub fn decode(
        &self,
        token: &str,
        expected_workspace_id: &str,
    ) -> Result<GlobalGraphContinuation, GlobalGraphContinuationTokenError> {
        if token.is_empty() || token.len() > TOKEN_MAX_BYTES {
            return Err(GlobalGraphContinuationTokenError::InvalidToken);
        }
        let mut parts = token.split('.');
        let schema = parts.next();
        let encoded = parts.next();
        let checksum = parts.next();
        if schema != Some(TOKEN_SCHEMA)
            || encoded.is_none()
            || checksum.is_none()
            || parts.next().is_some()
        {
            return Err(GlobalGraphContinuationTokenError::InvalidToken);
        }
        let bytes = hex_decode(encoded.unwrap())?;
        if bytes.len() > PAYLOAD_MAX_BYTES {
            return Err(GlobalGraphContinuationTokenError::InvalidToken);
        }
        let expected_checksum = hex_encode(&Sha256::digest(&bytes));
        if checksum.unwrap() != expected_checksum {
            return Err(GlobalGraphContinuationTokenError::InvalidToken);
        }
        let payload: ContinuationPayload = serde_json::from_slice(&bytes)
            .map_err(|_| GlobalGraphContinuationTokenError::InvalidToken)?;
        if payload.workspace_id != expected_workspace_id {
            return Err(GlobalGraphContinuationTokenError::WorkspaceMismatch);
        }
        let state = GlobalGraphContinuationState::new(
            &payload.workspace_id,
            &payload.source_revision,
            &payload.snapshot_identity,
            payload.document_cursor.as_deref(),
            payload.relation_cursor.as_deref(),
            payload.documents_exhausted,
            payload.relations_exhausted,
        )
        .map_err(|_| GlobalGraphContinuationTokenError::InvalidToken)?;
        GlobalGraphContinuation::restore(state)
            .map_err(|_| GlobalGraphContinuationTokenError::InvalidToken)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ContinuationPayload {
    workspace_id: String,
    source_revision: String,
    snapshot_identity: String,
    document_cursor: Option<String>,
    relation_cursor: Option<String>,
    documents_exhausted: bool,
    relations_exhausted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlobalGraphContinuationTokenError {
    InvalidState,
    InvalidToken,
    WorkspaceMismatch,
}

fn hex_encode(value: &[u8]) -> String {
    value.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn hex_decode(value: &str) -> Result<Vec<u8>, GlobalGraphContinuationTokenError> {
    if value.is_empty() || !value.len().is_multiple_of(2) {
        return Err(GlobalGraphContinuationTokenError::InvalidToken);
    }
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let high = hex_nibble(pair[0])?;
            let low = hex_nibble(pair[1])?;
            Ok(high << 4 | low)
        })
        .collect()
}

fn hex_nibble(value: u8) -> Result<u8, GlobalGraphContinuationTokenError> {
    match value {
        b'0'..=b'9' => Ok(value - b'0'),
        b'a'..=b'f' => Ok(value - b'a' + 10),
        _ => Err(GlobalGraphContinuationTokenError::InvalidToken),
    }
}
