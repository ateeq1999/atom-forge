//! Forge LS - Language Server entry point

use forge_ls::ForgeLanguageServer;
use tower_lsp::Server;

#[tokio::main]
async fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    
    log::info!("Starting Forge Language Server...");
    
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();
    
    let (service, socket) = tower_lsp::LspService::new(|client| ForgeLanguageServer::new(client));
    
    Server::new(stdin, stdout, socket).serve(service).await
}
