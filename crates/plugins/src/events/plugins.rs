use serde::{Deserialize, Serialize};

/// A message another plugin sent with `Plugins.post`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginMessage {
    /// The identifier of the plugin that sent it.
    pub from: String,
    /// What it is about: 1 to 64 letters of `a-z`, `0-9`, `_`, `.` or `-`.
    pub topic: String,
    /// Its data, up to 4096 bytes of UTF-8.
    pub payload: String,
}
