use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: String,
    pub name: String,
    pub price: f64,
    pub sku: String,
    pub category: String,
    pub stock: u32,
    pub image_url: Option<String>,
}

impl Product {
    pub fn new(name: impl Into<String>, price: f64, category: impl Into<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.into(),
            price,
            sku: format!("SKU-{}", &uuid::Uuid::new_v4().to_string()[..8]),
            category: category.into(),
            stock: 100,
            image_url: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CartItem {
    pub product: Product,
    pub quantity: u32,
}

impl CartItem {
    pub fn new(product: Product, quantity: u32) -> Self {
        Self { product, quantity }
    }

    pub fn total(&self) -> f64 {
        self.product.price * self.quantity as f64
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub items: Vec<CartItem>,
    pub subtotal: f64,
    pub tax: f64,
    pub discount: f64,
    pub total: f64,
    pub payment_method: PaymentMethod,
    pub created_at: u64,
    pub status: TransactionStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PaymentMethod {
    Cash,
    Card,
    Digital,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum TransactionStatus {
    Pending,
    Completed,
    Cancelled,
    Refunded,
}

impl Transaction {
    pub fn new(items: Vec<CartItem>, payment_method: PaymentMethod) -> Self {
        let subtotal: f64 = items.iter().map(|i| i.total()).sum();
        let tax = subtotal * 0.1; // 10% tax
        let total = subtotal + tax;

        Self {
            id: uuid::Uuid::new_v4().to_string(),
            items,
            subtotal,
            tax,
            discount: 0.0,
            total,
            payment_method,
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            status: TransactionStatus::Pending,
        }
    }

    pub fn apply_discount(&mut self, amount: f64) {
        self.discount = amount;
        self.total = self.subtotal + self.tax - self.discount;
    }

    pub fn complete(&mut self) {
        self.status = TransactionStatus::Completed;
    }

    pub fn cancel(&mut self) {
        self.status = TransactionStatus::Cancelled;
    }
}

pub struct PosStore {
    pub products: std::sync::Arc<tokio::sync::RwLock<HashMap<String, Product>>>,
    pub cart: std::sync::Arc<tokio::sync::RwLock<Vec<CartItem>>>,
    pub transactions: std::sync::Arc<tokio::sync::RwLock<Vec<Transaction>>>,
}

impl PosStore {
    pub fn new() -> Self {
        Self {
            products: std::sync::Arc::new(tokio::sync::RwLock::new(HashMap::new())),
            cart: std::sync::Arc::new(tokio::sync::RwLock::new(Vec::new())),
            transactions: std::sync::Arc::new(tokio::sync::RwLock::new(Vec::new())),
        }
    }

    pub fn with_demo_products() -> Self {
        let store = Self::new();
        
        let products = Arc::clone(&store.products);
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            rt.block_on(async {
                let demo_products = vec![
                    Product::new("Coffee", 3.99, "Beverages"),
                    Product::new("Sandwich", 7.99, "Food"),
                    Product::new("Salad", 5.99, "Food"),
                    Product::new("Juice", 2.99, "Beverages"),
                    Product::new("Muffin", 2.49, "Bakery"),
                    Product::new("Cookie", 1.99, "Bakery"),
                    Product::new("Tea", 2.49, "Beverages"),
                    Product::new("Bagel", 3.49, "Bakery"),
                ];
                
                let mut products = products.write().await;
                for p in demo_products {
                    products.insert(p.id.clone(), p);
                }
            });
        }).join().ok();
        
        store
    }

    pub async fn get_products(&self) -> Vec<Product> {
        let products = self.products.read().await;
        products.values().cloned().collect()
    }

    pub async fn get_product(&self, id: &str) -> Option<Product> {
        let products = self.products.read().await;
        products.get(id).cloned()
    }

    pub async fn add_to_cart(&self, product_id: &str, quantity: u32) -> Result<(), String> {
        let product = self.get_product(product_id).await
            .ok_or("Product not found")?;
        
        let mut cart = self.cart.write().await;
        
        if let Some(item) = cart.iter_mut().find(|i| i.product.id == product_id) {
            item.quantity += quantity;
        } else {
            cart.push(CartItem::new(product, quantity));
        }
        
        Ok(())
    }

    pub async fn remove_from_cart(&self, product_id: &str) {
        let mut cart = self.cart.write().await;
        cart.retain(|i| i.product.id != product_id);
    }

    pub async fn update_quantity(&self, product_id: &str, quantity: u32) {
        let mut cart = self.cart.write().await;
        if let Some(item) = cart.iter_mut().find(|i| i.product.id == product_id) {
            if quantity == 0 {
                cart.retain(|i| i.product.id != product_id);
            } else {
                item.quantity = quantity;
            }
        }
    }

    pub async fn clear_cart(&self) {
        let mut cart = self.cart.write().await;
        cart.clear();
    }

    pub async fn get_cart(&self) -> Vec<CartItem> {
        let cart = self.cart.read().await;
        cart.clone()
    }

    pub async fn cart_subtotal(&self) -> f64 {
        let cart = self.cart.read().await;
        cart.iter().map(|i| i.total()).sum()
    }

    pub async fn cart_tax(&self) -> f64 {
        self.cart_subtotal().await * 0.1
    }

    pub async fn cart_total(&self) -> f64 {
        let subtotal = self.cart_subtotal().await;
        let tax = self.cart_tax().await;
        subtotal + tax
    }

    pub async fn checkout(&self, payment_method: PaymentMethod) -> Result<Transaction, String> {
        let cart = self.cart.read().await;
        
        if cart.is_empty() {
            return Err("Cart is empty".to_string());
        }
        
        let mut transaction = Transaction::new(cart.clone(), payment_method);
        transaction.complete();
        
        let mut transactions = self.transactions.write().await;
        transactions.push(transaction.clone());
        
        drop(cart);
        self.clear_cart().await;
        
        Ok(transaction)
    }

    pub async fn get_transactions(&self) -> Vec<Transaction> {
        let transactions = self.transactions.read().await;
        transactions.clone()
    }

    pub async fn get_today_sales(&self) -> f64 {
        let transactions = self.transactions.read().await;
        let today = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        transactions.iter()
            .filter(|t| t.created_at > today - 86400 && t.status == TransactionStatus::Completed)
            .map(|t| t.total)
            .sum()
    }

    pub async fn transaction_count(&self) -> usize {
        let transactions = self.transactions.read().await;
        transactions.len()
    }
}

impl Default for PosStore {
    fn default() -> Self {
        Self::new()
    }
}
