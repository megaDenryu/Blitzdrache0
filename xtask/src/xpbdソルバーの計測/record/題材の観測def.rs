//! @explain 題材の観測: 方式の観測のうち、報告の題材の行(XPBD並列方式計測)から採る値。計測した拘束グラフの規模と、準備にかかった時間を持つ。

use crate::acceptance::{報告の行, 検収Error};

#[derive(Debug, Clone, PartialEq)]
pub(in super::super) struct 題材の観測 {
    pub(in super::super) 点の数: u64,
    pub(in super::super) 拘束の数: u64,
    pub(in super::super) 色の数: u64,
    pub(in super::super) グラフ生成ミリ秒: f64,
    pub(in super::super) 前計算ミリ秒: f64,
}

impl 題材の観測 {
    /// @explain 題材の行(見出し「XPBD並列方式計測」)から読む。
    pub(in super::super) fn try_parse報告の行(行: &報告の行) -> Result<Self, 検収Error> {
        Ok(Self {
            点の数: 行.try_parse等号で結ばれた語("点の数")?,
            拘束の数: 行.try_parse等号で結ばれた語("拘束の数")?,
            色の数: 行.try_parse等号で結ばれた語("色の数")?,
            グラフ生成ミリ秒: 行.try_parse等号で結ばれた語("グラフ生成ミリ秒")?,
            前計算ミリ秒: 行.try_parse等号で結ばれた語("前計算ミリ秒")?,
        })
    }
}
