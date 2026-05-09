use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Expected filename of the config
pub const CONFIG_FILENAME: &str = "contented.yaml";
pub const CONTENT_DIRNAME: &str = "content";
pub const OUTPUT_DIRNAME: &str = ".contentd";

/// The CLI's current config file version
pub const CURRENT_CONFIG_VERSION: &str = "v0.1";

/// Configuration file for contented in
/// a directory.
#[derive(Debug, Serialize, Deserialize)]
pub struct Conf {
    /// Configuration file version
    pub version: String,
    /// List of collections
    pub collections: Vec<CollectionConf>,
}

impl Default for Conf {
    fn default() -> Self {
        Self {
            version: CURRENT_CONFIG_VERSION.to_string(),
            collections: vec![],
        }
    }
}

/// Configuration for a single collection
#[derive(Debug, Serialize, Deserialize)]
pub struct CollectionConf {
    /// Path to collection directory
    pub src: String,
    /// Glob pattern(s) to include
    pub include: StrOrArr,
    /// Optional glob pattern(s) to exclude
    pub exclude: Option<StrOrArr>,
    /// Optional CEL expression for filtering results
    pub filter: Option<String>,
    /// JSON schema for resulting content
    pub schema: Value,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StrOrArr {
    Str(String),
    Strs(Vec<String>),
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortOrd {
    #[default]
    Asc,
    Desc,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SortConf {
    pub field: String,
    pub order: Option<SortOrd>,
}
