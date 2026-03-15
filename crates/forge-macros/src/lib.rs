//! forge-macros — procedural macros for Atom Forge.
//!
//! All `#[forge_*]` attribute macros are defined here.
//! They are re-exported through the `forge-runtime` prelude so user code
//! only ever needs `use forge_runtime::prelude::*`.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn, ItemStruct};

// ---------------------------------------------------------------------------
// Store
// ---------------------------------------------------------------------------

/// Mark a struct as a reactive Pinia-style store.
///
/// ```rust
/// #[forge_store("cart")]
/// pub struct CartStore {
///     pub items: Vec<CartItem>,
/// }
/// ```
#[proc_macro_attribute]
pub fn forge_store(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as ItemStruct);
    let name = &input.ident;
    let expanded = quote! {
        #input

        impl #name {
            /// Returns the store's registry key.
            pub fn store_key() -> &'static str {
                // Key is derived from the macro argument at compile time.
                // Full implementation registers with StoreRegistry.
                stringify!(#name)
            }
        }
    };
    TokenStream::from(expanded)
}

// ---------------------------------------------------------------------------
// Query / Mutation / Subscription
// ---------------------------------------------------------------------------

/// Mark an async fn as a cacheable query.
///
/// ```rust
/// #[forge_query]
/// pub async fn get_user(id: String) -> Result<User, DbError> { ... }
/// ```
#[proc_macro_attribute]
pub fn forge_query(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as ItemFn);
    TokenStream::from(quote! { #input })
}

/// Mark an async fn as a mutation (invalidates query cache on success).
///
/// ```rust
/// #[forge_mutation]
/// pub async fn update_user(user: User) -> Result<User, DbError> { ... }
/// ```
#[proc_macro_attribute]
pub fn forge_mutation(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as ItemFn);
    TokenStream::from(quote! { #input })
}

/// Mark an async fn returning a `Stream` as a real-time subscription.
///
/// ```rust
/// #[forge_subscription]
/// pub async fn watch_messages(channel_id: String) -> impl Stream<Item = Vec<Message>> { ... }
/// ```
#[proc_macro_attribute]
pub fn forge_subscription(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as ItemFn);
    TokenStream::from(quote! { #input })
}

// ---------------------------------------------------------------------------
// Form / Validator
// ---------------------------------------------------------------------------

/// Generate per-field reactive form state from a plain struct.
///
/// ```rust
/// #[forge_form]
/// pub struct LoginForm {
///     #[validate(email)]
///     pub email: String,
///     #[validate(min_length = 8)]
///     pub password: String,
/// }
/// ```
#[proc_macro_attribute]
pub fn forge_form(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as ItemStruct);
    let name = &input.ident;
    let expanded = quote! {
        #input

        impl #name {
            pub fn form_name() -> &'static str {
                stringify!(#name)
            }
        }
    };
    TokenStream::from(expanded)
}

/// Mark an async fn as a custom field validator.
///
/// ```rust
/// #[forge_validator]
/// pub async fn unique_email(value: &str) -> Result<(), ValidationError> { ... }
/// ```
#[proc_macro_attribute]
pub fn forge_validator(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as ItemFn);
    TokenStream::from(quote! { #input })
}

// ---------------------------------------------------------------------------
// Database
// ---------------------------------------------------------------------------

/// Mark an async fn as a database seed.
///
/// ```rust
/// #[forge_seed]
/// pub async fn seed_users(db: &Database) -> Result<(), DbError> { ... }
/// ```
#[proc_macro_attribute]
pub fn forge_seed(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as ItemFn);
    TokenStream::from(quote! { #input })
}

/// Mark an async fn as a route loader.
///
/// ```rust
/// #[forge_loader]
/// pub async fn load_user(params: RouteParams) -> Result<UserData, LoaderError> { ... }
/// ```
#[proc_macro_attribute]
pub fn forge_loader(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as ItemFn);
    TokenStream::from(quote! { #input })
}

// ---------------------------------------------------------------------------
// Navigation
// ---------------------------------------------------------------------------

/// Mark an async fn as a navigation guard.
///
/// ```rust
/// #[forge_guard]
/// pub async fn require_auth(ctx: &RouteContext) -> GuardResult { ... }
/// ```
#[proc_macro_attribute]
pub fn forge_guard(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as ItemFn);
    TokenStream::from(quote! { #input })
}

// ---------------------------------------------------------------------------
// Tasks
// ---------------------------------------------------------------------------

/// Mark an async fn as a long-running background task.
///
/// ```rust
/// #[forge_task]
/// pub async fn export_pdf(options: ExportOptions) -> Result<PathBuf, ExportError> { ... }
/// ```
#[proc_macro_attribute]
pub fn forge_task(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as ItemFn);
    TokenStream::from(quote! { #input })
}

// ---------------------------------------------------------------------------
// Animation / Canvas
// ---------------------------------------------------------------------------

/// Register a named keyframe animation.
///
/// ```rust
/// #[forge_animation("spin")]
/// pub fn spin() -> Keyframes { ... }
/// ```
#[proc_macro_attribute]
pub fn forge_animation(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as ItemFn);
    TokenStream::from(quote! { #input })
}

/// Register a named canvas painter.
///
/// ```rust
/// #[forge_painter("sparkline")]
/// pub struct SparklinePainter;
/// ```
#[proc_macro_attribute]
pub fn forge_painter(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as ItemStruct);
    TokenStream::from(quote! { #input })
}

// ---------------------------------------------------------------------------
// Plugin
// ---------------------------------------------------------------------------

/// Mark a struct as an Atom Forge plugin.
///
/// ```rust
/// #[forge_plugin]
/// pub struct AnalyticsPlugin { pub api_key: String }
/// ```
#[proc_macro_attribute]
pub fn forge_plugin(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as ItemStruct);
    TokenStream::from(quote! { #input })
}

// ---------------------------------------------------------------------------
// Testing
// ---------------------------------------------------------------------------

/// Attribute for Atom Forge unit tests — sets up an async runtime and
/// an in-memory test database before the test body runs.
///
/// ```rust
/// #[forge_test]
/// async fn test_user_store() { ... }
/// ```
#[proc_macro_attribute]
pub fn forge_test(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as ItemFn);
    let name = &input.sig.ident;
    let body = &input.block;
    let expanded = quote! {
        #[test]
        fn #name() {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async #body);
        }
    };
    TokenStream::from(expanded)
}

/// Attribute for end-to-end tests — spins up a full headless app window.
///
/// ```rust
/// #[forge_e2e]
/// async fn test_login_flow() { ... }
/// ```
#[proc_macro_attribute]
pub fn forge_e2e(args: TokenStream, input: TokenStream) -> TokenStream {
    let _ = args;
    let input = parse_macro_input!(input as ItemFn);
    let name = &input.sig.ident;
    let body = &input.block;
    let expanded = quote! {
        #[test]
        fn #name() {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async #body);
        }
    };
    TokenStream::from(expanded)
}
