//! 人物の配置ファイル: 暫定の配置ファイル。人物のフォルダーの配置を並べる。

use blitz_design::{MValueObject, M不変Data};

use crate::{人物の識別子, 人物の配置};

/// 人物の配置ファイルとは、暫定の配置ファイル(`人物/人物の配置.json`)の中身であり、人物の配置を書いた順に並べた値のことである。
/// 配置は世界の側のデータであり、世界の木ができたらこのファイルごと置き換える。読み込み専用であり、ファイルへ書き出す API は持たない。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct 人物の配置ファイル {
    配置list: Vec<人物の配置>,
}

impl M不変Data for 人物の配置ファイル {}
impl MValueObject for 人物の配置ファイル {}

impl 人物の配置ファイル {
    /// 配置の List から作る。
    pub fn new(配置list: Vec<人物の配置>) -> Self {
        Self { 配置list }
    }

    /// 人物の配置の List。書いた順である。
    pub fn 配置list(&self) -> &[人物の配置] {
        &self.配置list
    }

    /// 人物の識別子が配置に載っているか。
    pub fn 載せているか(&self, 人物: &人物の識別子) -> bool {
        self.配置list.iter().any(|配置| 配置.識別子() == 人物)
    }
}
