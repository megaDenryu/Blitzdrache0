//! 検証層の観測: 方式の観測のうち、報告の検証の行(XPBD検証)から採る値。検証層の状況と指摘の件数を持つ。

#[derive(Debug, Clone, PartialEq)]
pub(in super::super) struct 検証層の観測 {
    pub(in super::super) 検証層の状況: String,
    pub(in super::super) 検証件数: u64,
}
