pub mod auth;
pub mod bot;
pub mod config;
pub mod error;
pub mod health;
pub mod matrix;
pub mod mcp;
pub mod wait;

pub use config::Config;
pub use error::{AppError, Result};
