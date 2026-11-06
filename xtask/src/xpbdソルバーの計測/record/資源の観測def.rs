//! 資源の観測: 方式の観測のうち、報告の資源の行(XPBD資源)から採る値。バッファの大きさと、一刻みの計算の発行数と、原子演算の使用を持つ。

#[derive(Debug, Clone, PartialEq)]
pub(in super::super) struct 資源の観測 {
    pub(in super::super) バッファ合計バイト数: u64,
    pub(in super::super) 一刻みの計算の発行数: u64,
    pub(in super::super) 原子演算を使うか: bool,
}
