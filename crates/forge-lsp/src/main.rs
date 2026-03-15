//! forge-lsp — Language Server Protocol entry point

use forge_lsp::ForgeLanguageServer;
use tower_lsp::Server;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .with_writer(std::io::stderr)
        .init();

    tracing::info!("Starting Forge Language Server (forge-lsp)...");

    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let (service, socket) = tower_lsp::LspService::new(ForgeLanguageServer::new);

    Server::new(stdin, stdout, socket).serve(service).await
}
