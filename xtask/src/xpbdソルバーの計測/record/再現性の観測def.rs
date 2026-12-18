//! @explain 再現性の観測: 方式の観測のうち、報告の再現性の行(XPBD再現性)から採る値。同じ入力の2回の実行の一致と、位置の指紋を持つ。

use crate::acceptance::{判定Error, 判定の名前, 報告の行, 検収Error};

#[derive(Debug, Clone, PartialEq)]
pub(in super::super) struct 再現性の観測 {
    pub(in super::super) 位置が再現するか: bool,
    pub(in super::super) 乗数が再現するか: bool,
    pub(in super::super) 位置の指紋: String,
}

impl 再現性の観測 {
    /// @explain 再現性の行(見出し「XPBD再現性」)から読む。
    pub(in super::super) fn try_parse報告の行(行: &報告の行) -> Result<Self, 検収Error> {
        Ok(Self {
            位置が再現するか: 行.try_等号で結ばれた文字列("位置")? == "一致",
            乗数が再現するか: 行.try_等号で結ばれた文字列("乗数")? == "一致",
            位置の指紋: 行.try_等号で結ばれた文字列("位置の指紋")?,
        })
    }

    /// @explain 位置も乗数も、同じ入力の2回の実行で再現したか。
    pub(in super::super) fn 再現したか(&self) -> bool {
        self.位置が再現するか && self.乗数が再現するか
    }

    /// @contract 位置も乗数も、2回の実行でビット一致すること。名付けるは、量の名前から実行ごとの判定の名前を作る。
    pub(in super::super) fn check2回の実行がビット一致すること(&self, 名付ける: &impl Fn(&str) -> 判定の名前) -> Result<(), 判定Error> {
        名付ける("2回の実行の位置のビット一致").check真であること(self.位置が再現するか)?;
        名付ける("2回の実行の乗数のビット一致").check真であること(self.乗数が再現するか)
    }
}
