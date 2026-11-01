//! 同じ植生定義を持つ個体の並びを1群として書く。高さ・向き・大きさは焼くときに導く。

use serde::Serialize;

use super::書き出す散布の個体;
use crate::植生定義ID;

/// 書き出す散布の群とは、同じ植生定義を使う個体の並びを持つ、直列化のための値である。
#[derive(Debug, Serialize)]
#[allow(non_snake_case)]
pub struct 書き出す散布の群 {
    植生定義ID: 植生定義ID,
    個体一覧: Vec<書き出す散布の個体>,
}

impl 書き出す散布の群 {
    /// 個体の位置はチャンク原点からの値とする。配置識別子は群をまたいで重複させない。
    pub fn from植生の定義と個体list(植生の定義: 植生定義ID, 個体list: Vec<書き出す散布の個体>) -> Self {
        Self {
            植生定義ID: 植生の定義, 個体一覧: 個体list
        }
    }
}
