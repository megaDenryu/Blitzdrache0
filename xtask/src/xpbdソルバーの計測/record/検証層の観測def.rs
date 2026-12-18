//! @explain 検証層の観測: 方式の観測のうち、報告の検証の行(XPBD検証)から採る値。検証層の状況と指摘の件数を持つ。

use crate::acceptance::{判定Error, 判定の名前, 報告の行, 検収Error};

#[derive(Debug, Clone, PartialEq)]
pub(in super::super) struct 検証層の観測 {
    pub(in super::super) 検証層の状況: String,
    pub(in super::super) 検証件数: u64,
}

impl 検証層の観測 {
    /// @explain 検証の行(見出し「XPBD検証」)から読む。
    pub(in super::super) fn try_parse報告の行(行: &報告の行) -> Result<Self, 検収Error> {
        Ok(Self {
            検証層の状況: 行.try_等号で結ばれた文字列("状況")?,
            検証件数: 行.try_parse等号で結ばれた語("件数")?,
        })
    }

    /// @contract 検証層が有効で、指摘が0件であること。名付けるは、量の名前から実行ごとの判定の名前を作る。
    pub(in super::super) fn check指摘が零件であること(&self, 名付ける: &impl Fn(&str) -> 判定の名前) -> Result<(), 判定Error> {
        名付ける("検証層の状況").check文字列の一致(&self.検証層の状況, "有効")?;
        名付ける("検証層の指摘件数").check零件であること(self.検証件数)
    }
}
