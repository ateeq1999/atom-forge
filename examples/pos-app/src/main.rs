mod store;

use store::{PosStore, PaymentMethod, TransactionStatus};

fn main() {
    println!("POS System - Atom Forge Example");
    println!("=================================");
    println!();
    
    let store = PosStore::with_demo_products();
    
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        // Display products
        println!("Available Products:");
        println!("-------------------");
        for product in store.get_products().await {
            println!("  {} - ${:.2} ({})", product.name, product.price, product.category);
        }
        
        // Add items to cart
        println!("\nAdding items to cart...");
        
        let products = store.get_products().await;
        if let Some(first) = products.first() {
            store.add_to_cart(&first.id, 2).await.unwrap();
            println!("  Added 2x {}", first.name);
        }
        
        if let Some(second) = products.get(1) {
            store.add_to_cart(&second.id, 1).await.unwrap();
            println!("  Added 1x {}", second.name);
        }
        
        if let Some(third) = products.get(3) {
            store.add_to_cart(&third.id, 3).await.unwrap();
            println!("  Added 3x {}", third.name);
        }
        
        // Show cart
        println!("\nCart:");
        println!("------");
        for item in store.get_cart().await {
            println!("  {} x{} = ${:.2}", item.product.name, item.quantity, item.total());
        }
        
        println!("\n  Subtotal: ${:.2}", store.cart_subtotal().await);
        println!("  Tax (10%): ${:.2}", store.cart_tax().await);
        println!("  Total: ${:.2}", store.cart_total().await);
        
        // Checkout
        println!("\nChecking out with Cash...");
        match store.checkout(PaymentMethod::Cash).await {
            Ok(tx) => {
                println!("  Transaction ID: {}", &tx.id[..8]);
                println!("  Status: {:?}", tx.status);
                println!("  Total: ${:.2}", tx.total);
            }
            Err(e) => println!("  Error: {}", e),
        }
        
        // Show stats
        println!("\nDaily Statistics:");
        println!("-----------------");
        println!("  Transactions: {}", store.transaction_count().await);
        println!("  Today's Sales: ${:.2}", store.get_today_sales().await);
        
        // Add another transaction
        store.add_to_cart(&products[4].id, 1).await.unwrap();
        store.checkout(PaymentMethod::Card).await.unwrap();
        
        println!("\nAfter second transaction:");
        println!("  Transactions: {}", store.transaction_count().await);
        println!("  Today's Sales: ${:.2}", store.get_today_sales().await);
    });
    
    println!();
    println!("To run the full GUI app, use: forge dev");
}
