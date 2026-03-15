mod store;

use store::{TodoItem, TodoStore, TodoFilter};

fn main() {
    println!("Todo App - Atom Forge Example");
    println!("==============================");
    println!("This is a demonstration of the Atom Forge framework.");
    println!("In a full implementation, this would:");
    println!("1. Initialize the Atom Forge runtime");
    println!("2. Load the todo store");
    println!("3. Render the screens/ directory");
    println!("4. Handle user interactions");
    println!();
    
    // Demonstrate the store
    let store = TodoStore::new();
    
    // Add some demo items
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        store.add_item("Learn Atom Forge".to_string()).await;
        store.add_item("Build a Todo App".to_string()).await;
        store.add_item("Create more examples".to_string()).await;
        
        // Toggle an item
        let items = store.get_items().await;
        if let Some(first) = items.first() {
            store.toggle_item(&first.id).await;
        }
        
        // Print all items
        println!("Current items:");
        for item in store.get_items().await {
            let status = if item.completed { "[x]" } else { "[ ]" };
            println!("  {} {} (id: {})", status, item.title, &item.id[..8]);
        }
        
        println!();
        println!("Items remaining: {}", store.item_count().await);
        
        // Filter test
        store.set_filter(TodoFilter::Active).await;
        println!("Active items: {}", store.get_items().await.len());
        
        store.set_filter(TodoFilter::Completed).await;
        println!("Completed items: {}", store.get_items().await.len());
        
        store.set_filter(TodoFilter::All).await;
        println!("All items: {}", store.get_items().await.len());
    });
    
    println!();
    println!("To run the full GUI app, use: forge dev");
}
