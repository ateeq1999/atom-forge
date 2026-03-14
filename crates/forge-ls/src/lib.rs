//! Forge LS - Language Server for .atom files

use std::collections::HashMap;
use std::sync::Mutex;
use tower_lsp::LanguageServer;

pub struct ForgeLanguageServer {
    documents: Mutex<HashMap<String, String>>,
}

impl ForgeLanguageServer {
    pub fn new() -> Self {
        Self {
            documents: Mutex::new(HashMap::new()),
        }
    }
}

impl LanguageServer for ForgeLanguageServer {
    fn initialize(
        &self,
        params: tower_lsp::lsp::InitializeParams,
    ) -> tower_lsp::jsonrpc::Result<tower_lsp::lsp::InitializeResult> {
        Ok(tower_lsp::lsp::InitializeResult {
            server_info: Some(tower_lsp::lsp::ServerInfo {
                name: "forge-ls".to_string(),
                version: "0.1.0".to_string(),
            }),
            capabilities: tower_lsp::lsp::ServerCapabilities {
                text_document_sync: Some(tower_lsp::lsp::TextDocumentSyncCapability::Kind(
                    tower_lsp::lsp::TextDocumentSyncKind::Full,
                )),
                ..Default::default()
            },
            ..Default::default()
        })
    }

    fn shutdown(&self) -> tower_lsp::jsonrpc::Result<()> {
        Ok(())
    }
}

pub fn run_server() {
    let server = ForgeLanguageServer::new();
    tower_lsp::run_server(server);
}
