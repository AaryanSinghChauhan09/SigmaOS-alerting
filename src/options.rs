//! Command-line options for alerting.

/// Operating mode
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Mode {
    /// Default mode
    Default,
    /// Serve mode
    Serve,
    /// Check mode
    Check,
    /// Silence mode
    Silence,
    /// Resolve mode
    Resolve,
    /// Status mode
    Status,
    /// Config mode
    Config,
}

/// Command-line options
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Options {
    /// Operating mode
    pub mode: Mode,
    /// Config file path
    pub config_path: String,
    /// Verbose output
    pub verbose: bool,
    /// Quiet mode
    pub quiet: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            mode: Mode::Default,
            config_path: String::new(),
            verbose: false,
            quiet: false,
        }
    }
}
