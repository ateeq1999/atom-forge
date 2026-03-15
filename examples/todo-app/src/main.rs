mod store;

use forge_runtime::prelude::*;

#[tokio::main]
async fn main() {
    AtomForge::new()
        .screens("screens/")
        .components("components/")
        .run()
        .await;
}
