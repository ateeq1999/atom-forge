//! Forge LS - Language Server for .atom files

use std::collections::HashMap;
use std::sync::Mutex;
use tower_lsp::jsonrpc::{Error, ErrorCode, Result};
use tower_lsp::lsp::{diagnostic::Diagnostic, *};
use tower_lsp::{LanguageServer, LspServer, Method};

pub struct ForgeLanguageServer {
    documents: Mutex<HashMap<String, String>>,
    analysis: Mutex<AnalysisState>,
}

struct AnalysisState {
    stores: Vec<StoreInfo>,
    queries: Vec<QueryInfo>,
    components: Vec<ComponentInfo>,
}

#[derive(Debug, Clone)]
struct StoreInfo {
    name: String,
    fields: Vec<String>,
    file: String,
}

#[derive(Debug, Clone)]
struct QueryInfo {
    name: String,
    file: String,
}

#[derive(Debug, Clone)]
struct ComponentInfo {
    name: String,
    props: Vec<String>,
    file: String,
}

impl ForgeLanguageServer {
    pub fn new() -> Self {
        Self {
            documents: Mutex::new(HashMap::new()),
            analysis: Mutex::new(AnalysisState {
                stores: Vec::new(),
                queries: Vec::new(),
                components: Vec::new(),
            }),
        }
    }
}

impl LanguageServer for ForgeLanguageServer {
    fn initialize(&self, params: InitializeParams) -> Result<InitializeResult> {
        Ok(InitializeResult {
            server_info: Some(ServerInfo {
                name: "forge-ls".to_string(),
                version: "0.1.0".to_string(),
            }),
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::Full,
                )),
                completion_provider: Some(CompletionOptions::default()),
                hover_provider: Some(true),
                definition_provider: Some(true),
                rename_provider: Some(true),
                diagnostics_provider: Some(true),
                ..Default::default()
            },
            ..Default::default()
        })
    }

    fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    fn text_document_did_open(&self, params: DidOpenTextDocumentParams) {
        let mut docs = self.documents.lock().unwrap();
        docs.insert(
            params.text_document.uri.to_string(),
            params.text_document.text,
        );
    }

    fn text_document_did_change(&self, params: DidChangeTextDocumentParams) {
        let mut docs = self.documents.lock().unwrap();
        if let Some(content) = params.content_changes.first() {
            docs.insert(params.text_document.uri.to_string(), content.text.clone());
        }
    }

    fn text_document_did_save(&self, params: DidSaveTextDocumentParams) {
        let uri = params.text_document.uri.to_string();

        if let Ok(analysis) = self.analysis.lock() {
            let diagnostics = self.analyze_file(&uri);

            // In a real implementation, we'd send diagnostics to the client
            log::info!("Analyzed {}: {} diagnostics", uri, diagnostics.len());
        }
    }

    fn text_document_completion(&self, params: CompletionParams) -> Result<Option<CompletionList>> {
        let uri = params.text_document.uri.to_string();

        let items = vec![
            // Directives
            CompletionItem::new_simple("@if".to_string(), "Conditional block".to_string()),
            CompletionItem::new_simple("@each".to_string(), "Loop over items".to_string()),
            CompletionItem::new_simple("@use".to_string(), "Use component".to_string()),
            CompletionItem::new_simple("@store".to_string(), "Inject store".to_string()),
            CompletionItem::new_simple("@query".to_string(), "Execute query".to_string()),
            CompletionItem::new_simple("@mutation".to_string(), "Execute mutation".to_string()),
            CompletionItem::new_simple("@on_mount".to_string(), "Lifecycle hook".to_string()),
            CompletionItem::new_simple("@props".to_string(), "Component props".to_string()),
            CompletionItem::new_simple("@slot".to_string(), "Slot definition".to_string()),
            CompletionItem::new_simple("@fill".to_string(), "Fill slot".to_string()),
            // Widgets
            CompletionItem::new_simple("@text".to_string(), "Text widget".to_string()),
            CompletionItem::new_simple("@vstack".to_string(), "Vertical stack".to_string()),
            CompletionItem::new_simple("@hstack".to_string(), "Horizontal stack".to_string()),
            CompletionItem::new_simple("@button".to_string(), "Button widget".to_string()),
            CompletionItem::new_simple("@input".to_string(), "Input widget".to_string()),
        ];

        Ok(Some(CompletionList::new(false, items)))
    }

    fn text_document_hover(&self, params: HoverParams) -> Result<Option<Hover>> {
        let uri = params.text_document.uri.to_string();
        let position = params.position;

        Ok(Some(Hover::new(
            vec![MarkedString::String("Hover info placeholder".to_string())],
            Some(Range::new(
                Position::new(position.line, position.character),
                Position::new(position.line, position.character + 10),
            )),
        )))
    }

    fn text_document_definition(&self, params: DefinitionParams) -> Result<Option<Location>> {
        let uri = params.text_document.uri.to_string();

        Ok(Some(Location::new(
            Url::parse("file:///src/stores/main.rs").unwrap(),
            Range::new(Position::new(0, 0), Position::new(10, 0)),
        )))
    }

    fn text_document_rename(&self, params: RenameParams) -> Result<Option<WorkspaceEdit>> {
        Ok(Some(WorkspaceEdit::default()))
    }
}

impl ForgeLanguageServer {
    fn analyze_file(&self, uri: &str) -> Vec<Diagnostic> {
        let docs = self.documents.lock().unwrap();

        if let Some(content) = docs.get(uri) {
            let mut diagnostics = Vec::new();

            for (line_idx, line) in content.lines().enumerate() {
                if line.contains("@use") && !line.contains("'") {
                    diagnostics.push(Diagnostic::new(
                        Range::new(
                            Position::new(line_idx as u32, 0),
                            Position::new(line_idx as u32, line.len() as u32),
                        ),
                        Some(DiagnosticSeverity::ERROR),
                        None,
                        Some("Missing component path".to_string()),
                    ));
                }
            }

            diagnostics
        } else {
            Vec::new()
        }
    }
}

pub fn run_server() {
    env_logger::init();

    let server = ForgeLanguageServer::new();
    tower_lsp::run_server(server);
}
