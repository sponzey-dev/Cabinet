//! Bounded stdio I/O loop for the I/O-free bundled MCP bootstrap session.

use std::io::{Read, Write};

use crate::{
    mcp_bootstrap_session::McpBootstrapSession, mcp_knowledge_session::McpKnowledgeSession,
    mcp_stdio_line::McpStdioLine,
};

/// Minimal I/O-free MCP session contract consumed by the bounded stdio transport.
pub trait McpStdioSession {
    /// Handles one complete framed transport message.
    fn handle_transport_bytes(&mut self, bytes: &[u8]) -> Option<serde_json::Value>;

    /// Closes the session after stdin reaches EOF.
    fn end_of_input(&mut self) -> Result<(), ()>;
}

impl McpStdioSession for McpBootstrapSession {
    fn handle_transport_bytes(&mut self, bytes: &[u8]) -> Option<serde_json::Value> {
        Self::handle_transport_bytes(self, bytes)
    }

    fn end_of_input(&mut self) -> Result<(), ()> {
        Self::end_of_input(self).map_err(|_| ())
    }
}

impl McpStdioSession for McpKnowledgeSession<'_> {
    fn handle_transport_bytes(&mut self, bytes: &[u8]) -> Option<serde_json::Value> {
        Self::handle_transport_bytes(self, bytes)
    }

    fn end_of_input(&mut self) -> Result<(), ()> {
        Self::end_of_input(self).map_err(|_| ())
    }
}

/// Runs the bounded MCP bootstrap protocol over arbitrary stdin/stdout-compatible streams.
pub fn run_mcp_bootstrap_stdio(
    mut input: impl Read,
    output: &mut impl Write,
) -> Result<(), McpStdioRuntimeError> {
    let mut session = McpBootstrapSession::new();
    run_mcp_stdio_session(&mut session, &mut input, output)
}

/// Runs any I/O-free MCP session over bounded newline-delimited stdin/stdout streams.
pub fn run_mcp_stdio_session(
    session: &mut impl McpStdioSession,
    mut input: impl Read,
    output: &mut impl Write,
) -> Result<(), McpStdioRuntimeError> {
    while let Some(line) = read_transport_line(&mut input)? {
        if let Some(response) = session.handle_transport_bytes(&line) {
            serde_json::to_writer(&mut *output, &response)
                .map_err(|_| McpStdioRuntimeError::OutputWrite)?;
            output
                .write_all(b"\n")
                .map_err(|_| McpStdioRuntimeError::OutputWrite)?;
        }
    }
    session
        .end_of_input()
        .map_err(|_| McpStdioRuntimeError::SessionClosed)?;
    output
        .flush()
        .map_err(|_| McpStdioRuntimeError::OutputWrite)
}

/// Stable, content-free stdio runtime failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpStdioRuntimeError {
    /// Stdin could not be read.
    InputRead,
    /// One inbound physical line exceeded the fixed framing bound.
    InputTooLarge,
    /// Stdout could not accept a complete JSON-RPC response line.
    OutputWrite,
    /// The session was terminal before the runtime observed EOF.
    SessionClosed,
}

fn read_transport_line(input: &mut impl Read) -> Result<Option<Vec<u8>>, McpStdioRuntimeError> {
    let mut bytes = Vec::with_capacity(1024);
    let maximum_transport_bytes = McpStdioLine::MAX_BYTES + 2;
    loop {
        if bytes.len() >= maximum_transport_bytes {
            return Err(McpStdioRuntimeError::InputTooLarge);
        }
        let mut byte = [0_u8; 1];
        match input
            .read(&mut byte)
            .map_err(|_| McpStdioRuntimeError::InputRead)?
        {
            0 if bytes.is_empty() => return Ok(None),
            0 => return Ok(Some(bytes)),
            _ => {
                bytes.push(byte[0]);
                if byte[0] == b'\n' {
                    return Ok(Some(bytes));
                }
            }
        }
    }
}
