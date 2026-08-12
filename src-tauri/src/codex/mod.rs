mod app_server;
mod cli;
mod error;
mod manager;
mod model;
mod project;

pub(crate) use cli::configure_external_command;
#[cfg(feature = "desktop-app")]
pub use manager::CodexManager;
#[cfg(feature = "desktop-app")]
pub use model::{
    CodexSession, CreatedSession, PendingInteraction, RuntimeStatus, SessionConversation,
    StartedTurn,
};
