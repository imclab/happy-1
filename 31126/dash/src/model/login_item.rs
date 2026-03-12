use serde::Serialize;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize)]
pub struct LoginItem {
    pub name: String,
    pub item_type: LoginItemType,
    pub enabled: bool,
    pub path: Option<PathBuf>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[allow(dead_code)]
pub enum LoginItemType {
    Application,
    LaunchAgent,
    BackgroundTask,
}
