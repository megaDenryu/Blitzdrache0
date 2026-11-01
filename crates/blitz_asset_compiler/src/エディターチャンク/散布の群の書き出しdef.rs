//! 同じ植生定義を持つ個体の並びを1群として書く。高さ・向き・大きさは焼くときに導く。

use serde::Serialize;

use crate::植生定義ID;
use super::散布の個体の書き出し;

/// 散布の群の書き出しとは、同じ植生定義を使う個体の並びを持つ、直列化のための値である。
#[derive(Debug, Serialize)]
#[allow(non_snake_case)]
pub struct 散布の群の書き出し {
    植生定義ID: 植生定義ID,
    個体一覧: Vec<散布の個体の書き出し>,
}

impl 散布の群の書き出し {
    /// 個体の位置はチャンク原点からの値とする。配置識別子は群をまたいで重複させない。
    pub fn new(植生定義ID: 植生定義ID, 個体の並び: Vec<散布の個体の書き出し>) -> Self {
        Self { 植生定義ID, 個体一覧: 個体の並び }
    }
}

