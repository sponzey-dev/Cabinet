//! Bounded newline-delimited message boundary for the MCP stdio transport.
//!
//! JSON-RPC parsing and I/O loops deliberately remain outside this value object.

/// A validated, single UTF-8 message line received over MCP stdio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpStdioLine(String);

impl McpStdioLine {
    /// Largest accepted message payload, excluding its optional terminal newline.
    pub const MAX_BYTES: usize = 256 * 1024;

    /// Validates one transport line and removes only its terminal LF or CRLF delimiter.
    pub fn from_transport_bytes(bytes: &[u8]) -> Result<Self, McpStdioLineError> {
        let bytes = strip_terminal_newline(bytes);
        if bytes.len() > Self::MAX_BYTES {
            return Err(McpStdioLineError::TooLarge);
        }
        if bytes.is_empty() {
            return Err(McpStdioLineError::Empty);
        }
        if bytes.iter().any(|byte| matches!(byte, b'\n' | b'\r')) {
            return Err(McpStdioLineError::EmbeddedNewline);
        }
        let value = std::str::from_utf8(bytes).map_err(|_| McpStdioLineError::InvalidUtf8)?;
        Ok(Self(value.to_string()))
    }

    /// Returns the JSON-RPC candidate without its transport delimiter.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Stable reasons a stdio line is not safe to pass to JSON-RPC dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpStdioLineError {
    /// The transport message has no payload.
    Empty,
    /// More than one physical line was supplied.
    EmbeddedNewline,
    /// The line is not valid UTF-8.
    InvalidUtf8,
    /// The bounded message limit was exceeded.
    TooLarge,
}

fn strip_terminal_newline(bytes: &[u8]) -> &[u8] {
    let Some(without_lf) = bytes.strip_suffix(b"\n") else {
        return bytes;
    };
    without_lf.strip_suffix(b"\r").unwrap_or(without_lf)
}
