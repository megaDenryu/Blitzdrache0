//! @explain 資源の観測: 方式の観測のうち、報告の資源の行(XPBD資源)から採る値。バッファの大きさと、一刻みの計算の発行数と、原子演算の使用を持つ。

use crate::acceptance::{報告の行, 検収Error};

#[derive(Debug, Clone, PartialEq)]
pub(in super::super) struct 資源の観測 {
    pub(in super::super) バッファ合計バイト数: u64,
    pub(in super::super) 一刻みの計算の発行数: u64,
    pub(in super::super) 原子演算を使うか: bool,
}

impl 資源の観測 {
    /// @explain 資源の行(見出し「XPBD資源」)から読む。
    pub(in super::super) fn try_parse報告の行(行: &報告の行) -> Result<Self, 検収Error> {
        Ok(Self {
            バッファ合計バイト数: 行.try_parse等号で結ばれた語("バッファ合計バイト数")?,
            一刻みの計算の発行数: 行.try_parse等号で結ばれた語("一刻みの計算の発行数")?,
            原子演算を使うか: 行.try_等号で結ばれた文字列("原子演算")? == "あり",
        })
    }
}
