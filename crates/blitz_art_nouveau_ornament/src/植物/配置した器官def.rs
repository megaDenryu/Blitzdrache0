//! 配置した器官。

use std::sync::Arc;

use super::{器官の付き方, 器官の番号, 器官の絵};
use crate::幾何::角;

/// 配置した器官とは、場面の定義の器官を、茎に付けて開き始める時刻まで決めたもののことである。
#[derive(Debug, Clone)]
pub struct 配置した器官 {
    pub(super) 番号: 器官の番号,
    pub(super) 絵: Arc<dyn 器官の絵>,
    pub(super) 付き方: 器官の付き方,
    pub(super) 相対の向き: 角,
    pub(super) 開始時刻: f64,
    pub(super) 開く時間: f64,
}
