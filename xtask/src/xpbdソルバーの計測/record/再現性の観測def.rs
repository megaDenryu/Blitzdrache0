//! 再現性の観測: 方式の観測のうち、報告の再現性の行(XPBD再現性)から採る値。同じ入力の2回の実行の一致と、位置の指紋を持つ。

#[derive(Debug, Clone, PartialEq)]
pub(in super::super) struct 再現性の観測 {
    pub(in super::super) 位置が再現するか: bool,
    pub(in super::super) 乗数が再現するか: bool,
    pub(in super::super) 位置の指紋: String,
}
