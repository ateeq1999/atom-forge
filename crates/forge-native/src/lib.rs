//! forge-native — OS-integration layer for Atom Forge
//!
//! Provides clipboard, keyboard shortcuts, native notifications, IPC,
//! window decorations, printing, and PDF export.

pub mod clipboard;
pub mod ipc;
pub mod notifications;
pub mod pdf;
pub mod print;
pub mod shortcuts;
pub mod window_decorations;

pub use clipboard::{Clipboard, ClipboardContent};
pub use ipc::{IpcBridge, IpcChannel, IpcMessage, IpcProcess};
pub use notifications::{Notification, NotificationManager, NotificationOptions, NotificationPriority};
pub use pdf::{PdfDocument, PdfExporter, PdfOptions, PdfOrientation, PdfPaperSize, PdfPage, PdfPageContent};
pub use print::{PrintJob, PrintJobStatus, PrintManager, PrintOptions, PrintOrientation, PrintPaperSize, PrinterInfo};
pub use shortcuts::{KeyCombo, KeyModifier, ShortcutManager};
pub use window_decorations::{CustomWindowManager, CustomWindowOptions, TitleBarStyle, WindowDecorationsMode};
