//! Forge LS - Language Server for .atom files

use lsp_types as lsp;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_lsp::LanguageServer;

pub struct ForgeLanguageServer {
    client: tower_lsp::Client,
    documents: Arc<RwLock<DocumentStore>>,
}

#[derive(Debug, Default)]
pub struct DocumentStore {
    pub files: HashMap<lsp::Url, String>,
}

impl ForgeLanguageServer {
    pub fn new(client: tower_lsp::Client) -> Self {
        Self {
            client,
            documents: Arc::new(RwLock::new(DocumentStore::default())),
        }
    }

    fn analyze_document(&self, content: &str) -> Vec<lsp::Diagnostic> {
        let mut diagnostics = Vec::new();

        for (line_idx, line) in content.lines().enumerate() {
            let line_num = line_idx as u32;

            if line.contains("@unknown(") {
                diagnostics.push(lsp::Diagnostic {
                    range: lsp::Range {
                        start: lsp::Position {
                            line: line_num,
                            character: 0,
                        },
                        end: lsp::Position {
                            line: line_num,
                            character: line.len() as u32,
                        },
                    },
                    severity: Some(lsp::DiagnosticSeverity::WARNING),
                    code: Some(lsp::NumberOrString::String("unknown-directive".to_string())),
                    message: "Unknown directive".to_string(),
                    source: Some("forge-ls".to_string()),
                    related_information: None,
                    tags: None,
                    data: None,
                    code_description: None,
                });
            }

            let open_braces = line.matches("{{").count();
            let close_braces = line.matches("}}").count();
            if open_braces != close_braces {
                diagnostics.push(lsp::Diagnostic {
                    range: lsp::Range {
                        start: lsp::Position {
                            line: line_num,
                            character: 0,
                        },
                        end: lsp::Position {
                            line: line_num,
                            character: line.len() as u32,
                        },
                    },
                    severity: Some(lsp::DiagnosticSeverity::ERROR),
                    code: Some(lsp::NumberOrString::String("invalid-braces".to_string())),
                    message: "Mismatched braces".to_string(),
                    source: Some("forge-ls".to_string()),
                    related_information: None,
                    tags: None,
                    data: None,
                    code_description: None,
                });
            }
        }

        diagnostics
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for ForgeLanguageServer {
    async fn initialize(
        &self,
        _params: lsp::InitializeParams,
    ) -> tower_lsp::jsonrpc::Result<lsp::InitializeResult> {
        tracing::info!("Initializing Forge Language Server");

        Ok(lsp::InitializeResult {
            capabilities: lsp::ServerCapabilities {
                text_document_sync: Some(lsp::TextDocumentSyncCapability::Kind(
                    lsp::TextDocumentSyncKind::FULL,
                )),
                completion_provider: Some(lsp::CompletionOptions {
                    resolve_provider: None,
                    trigger_characters: Some(vec!["@".to_string(), " ".to_string()]),
                    work_done_progress_options: Default::default(),
                    all_commit_characters: None,
                    completion_item: None,
                }),
                hover_provider: Some(lsp::HoverProviderCapability::Simple(true)),
                definition_provider: Some(lsp::OneOf::Left(true)),
                references_provider: Some(lsp::OneOf::Left(true)),
                code_action_provider: Some(lsp::CodeActionProviderCapability::Simple(true)),
                ..Default::default()
            },
            server_info: Some(lsp::ServerInfo {
                name: "forge-ls".to_string(),
                version: Some("0.1.0".to_string()),
            }),
        })
    }

    async fn initialized(&self, _params: lsp::InitializedParams) {
        tracing::info!("Forge Language Server initialized");
    }

    async fn shutdown(&self) -> tower_lsp::jsonrpc::Result<()> {
        tracing::info!("Shutting down Forge Language Server");
        Ok(())
    }

    async fn did_open(&self, params: lsp::DidOpenTextDocumentParams) {
        let uri = params.text_document.uri.clone();
        let content = params.text_document.text;

        {
            let mut docs = self.documents.write().await;
            docs.files.insert(uri.clone(), content.clone());
        }

        let diagnostics = self.analyze_document(&content);
        if !diagnostics.is_empty() {
            self.client
                .publish_diagnostics(uri, diagnostics, None)
                .await;
        }
    }

    async fn did_change(&self, params: lsp::DidChangeTextDocumentParams) {
        let uri = params.text_document.uri.clone();

        if let Some(change) = params.content_changes.into_iter().last() {
            {
                let mut docs = self.documents.write().await;
                docs.files.insert(uri.clone(), change.text.clone());
            }

            let diagnostics = self.analyze_document(&change.text);
            self.client
                .publish_diagnostics(uri, diagnostics, None)
                .await;
        }
    }

    async fn did_close(&self, params: lsp::DidCloseTextDocumentParams) {
        let mut docs = self.documents.write().await;
        docs.files.remove(&params.text_document.uri);
    }

    async fn completion(
        &self,
        params: lsp::CompletionParams,
    ) -> tower_lsp::jsonrpc::Result<Option<lsp::CompletionResponse>> {
        let docs = self.documents.read().await;
        let uri = params.text_document_position.text_document.uri.clone();
        let content = docs.files.get(&uri);

        let mut items = Vec::new();

        if let Some(text) = content {
            let line = params.text_document_position.position.line as usize;
            let lines: Vec<&str> = text.lines().collect();

            if let Some(current_line) = lines.get(line) {
                if current_line.contains('@') {
                    items.extend(self.get_directive_completions());
                } else if current_line.contains("class=") || current_line.contains("id=") {
                    items.extend(self.get_prop_completions());
                }
            }
        }

        items.extend(self.get_widget_completions());

        Ok(Some(lsp::CompletionResponse::Array(items)))
    }

    async fn hover(
        &self,
        params: lsp::HoverParams,
    ) -> tower_lsp::jsonrpc::Result<Option<lsp::Hover>> {
        let docs = self.documents.read().await;
        let uri = params
            .text_document_position_params
            .text_document
            .uri
            .clone();
        let content = docs.files.get(&uri);

        if let Some(text) = content {
            let line = params.text_document_position_params.position.line as usize;
            let lines: Vec<&str> = text.lines().collect();

            if let Some(current_line) = lines.get(line) {
                for directive in DIRECTIVES {
                    if current_line.contains(&format!("@{}", directive.name)) {
                        return Ok(Some(lsp::Hover {
                            contents: lsp::HoverContents::Markup(lsp::MarkupContent {
                                kind: lsp::MarkupKind::Markdown,
                                value: format!(
                                    "**@{}**\n\n{}",
                                    directive.name, directive.description
                                ),
                            }),
                            range: None,
                        }));
                    }
                }
            }
        }

        Ok(None)
    }

    async fn goto_definition(
        &self,
        _params: lsp::GotoDefinitionParams,
    ) -> tower_lsp::jsonrpc::Result<Option<lsp::GotoDefinitionResponse>> {
        Ok(None)
    }

    async fn references(
        &self,
        _params: lsp::ReferenceParams,
    ) -> tower_lsp::jsonrpc::Result<Option<Vec<lsp::Location>>> {
        Ok(None)
    }

    async fn code_action(
        &self,
        params: lsp::CodeActionParams,
    ) -> tower_lsp::jsonrpc::Result<Option<Vec<lsp::CodeActionOrCommand>>> {
        let docs = self.documents.read().await;
        let uri = params.text_document.uri.clone();
        let content = docs.files.get(&uri);

        let mut actions = Vec::new();

        if let Some(text) = content {
            let line = params.range.start.line as usize;
            let lines: Vec<&str> = text.lines().collect();

            if let Some(current_line) = lines.get(line) {
                if current_line.contains("@unknown") {
                    actions.push(lsp::CodeActionOrCommand::CodeAction(lsp::CodeAction {
                        title: "Remove unknown directive".to_string(),
                        kind: Some(lsp::CodeActionKind::QUICKFIX),
                        diagnostics: None,
                        edit: Some(lsp::WorkspaceEdit::default()),
                        command: None,
                        is_preferred: None,
                        disabled: None,
                        data: None,
                    }));
                }
            }
        }

        Ok(Some(actions))
    }
}

impl ForgeLanguageServer {
    fn get_directive_completions(&self) -> Vec<lsp::CompletionItem> {
        DIRECTIVES
            .iter()
            .map(|d| lsp::CompletionItem {
                label: format!("@{}", d.name),
                kind: Some(lsp::CompletionItemKind::KEYWORD),
                detail: Some(d.description.to_string()),
                documentation: Some(lsp::Documentation::String(d.description.to_string())),
                ..Default::default()
            })
            .collect()
    }

    fn get_prop_completions(&self) -> Vec<lsp::CompletionItem> {
        PROPS
            .iter()
            .map(|p| lsp::CompletionItem {
                label: p.name.to_string(),
                kind: Some(lsp::CompletionItemKind::PROPERTY),
                detail: Some(p.value_type.to_string()),
                documentation: Some(lsp::Documentation::String(p.description.to_string())),
                ..Default::default()
            })
            .collect()
    }

    fn get_widget_completions(&self) -> Vec<lsp::CompletionItem> {
        WIDGETS
            .iter()
            .map(|w| lsp::CompletionItem {
                label: format!("<{}>", w.name),
                kind: Some(lsp::CompletionItemKind::CLASS),
                detail: Some(w.description.to_string()),
                ..Default::default()
            })
            .collect()
    }
}

struct DirectiveInfo {
    name: &'static str,
    description: &'static str,
}

struct PropInfo {
    name: &'static str,
    value_type: &'static str,
    description: &'static str,
}

struct WidgetInfo {
    name: &'static str,
    description: &'static str,
}

const DIRECTIVES: &[DirectiveInfo] = &[
    DirectiveInfo {
        name: "if",
        description: "Conditional rendering",
    },
    DirectiveInfo {
        name: "for",
        description: "Loop over items",
    },
    DirectiveInfo {
        name: "store",
        description: "Inject store into context",
    },
    DirectiveInfo {
        name: "query",
        description: "Execute a query",
    },
    DirectiveInfo {
        name: "navigate",
        description: "Navigate to a route",
    },
    DirectiveInfo {
        name: "on_mount",
        description: "Run code on mount",
    },
    DirectiveInfo {
        name: "on_update",
        description: "Run code on update",
    },
    DirectiveInfo {
        name: "on_unmount",
        description: "Run code on unmount",
    },
    DirectiveInfo {
        name: "bind",
        description: "Two-way binding",
    },
    DirectiveInfo {
        name: "transition",
        description: "Add transition",
    },
    DirectiveInfo {
        name: "animate",
        description: "Add animation",
    },
    DirectiveInfo {
        name: "keyframe",
        description: "Apply keyframe",
    },
    DirectiveInfo {
        name: "draggable",
        description: "Make element draggable",
    },
    DirectiveInfo {
        name: "droppable",
        description: "Make element a drop target",
    },
    DirectiveInfo {
        name: "t",
        description: "Translation key",
    },
    DirectiveInfo {
        name: "catch",
        description: "Error boundary",
    },
    DirectiveInfo {
        name: "aria",
        description: "ARIA attributes",
    },
];

const PROPS: &[PropInfo] = &[
    PropInfo {
        name: "class",
        value_type: "string",
        description: "CSS classes",
    },
    PropInfo {
        name: "id",
        value_type: "string",
        description: "Element ID",
    },
    PropInfo {
        name: "style",
        value_type: "string",
        description: "Inline styles",
    },
    PropInfo {
        name: "disabled",
        value_type: "bool",
        description: "Disabled state",
    },
    PropInfo {
        name: "placeholder",
        value_type: "string",
        description: "Placeholder text",
    },
    PropInfo {
        name: "value",
        value_type: "any",
        description: "Input value",
    },
    PropInfo {
        name: "src",
        value_type: "string",
        description: "Image/source URL",
    },
    PropInfo {
        name: "alt",
        value_type: "string",
        description: "Alternative text",
    },
    PropInfo {
        name: "href",
        value_type: "string",
        description: "Link URL",
    },
    PropInfo {
        name: "type",
        value_type: "string",
        description: "Input type",
    },
];

const WIDGETS: &[WidgetInfo] = &[
    WidgetInfo {
        name: "Text",
        description: "Text content",
    },
    WidgetInfo {
        name: "Button",
        description: "Clickable button",
    },
    WidgetInfo {
        name: "Input",
        description: "Text input",
    },
    WidgetInfo {
        name: "VStack",
        description: "Vertical stack layout",
    },
    WidgetInfo {
        name: "HStack",
        description: "Horizontal stack layout",
    },
    WidgetInfo {
        name: "ZStack",
        description: "Stacked layout",
    },
    WidgetInfo {
        name: "Image",
        description: "Image element",
    },
    WidgetInfo {
        name: "Card",
        description: "Card container",
    },
    WidgetInfo {
        name: "Dialog",
        description: "Modal dialog",
    },
    WidgetInfo {
        name: "List",
        description: "List container",
    },
];
