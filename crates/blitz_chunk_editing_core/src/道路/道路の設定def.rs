//! @proof @purpose @see 道路の設定: 道路1本の、制御点の列のほかに持つ値(全幅・散布除外バッファ・細分割数)の組。
//! 新しい道を始めるときの既定値と、分岐元から受け継ぐ値と、「道路の設定を変える」のコマンドが運ぶ値を、この1つの型で表す。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「道路の約束」の規則2。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

use crate::道路の形の計算::{散布除外バッファ, 道路の全幅, 道路の細分割数};

/// @proof 道路の設定とは、道路1本の全幅と散布除外バッファと細分割数の組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 道路の設定 {
    全幅: 道路の全幅,
    散布除外バッファ: 散布除外バッファ,
    細分割数: 道路の細分割数,
}

impl M不変Data for 道路の設定 {}
impl MValueObject for 道路の設定 {}

impl 道路の設定 {
    /// @explain 検査を通った全幅と散布除外バッファと細分割数から作る。
    pub fn new(全幅: 道路の全幅, 散布除外バッファ: 散布除外バッファ, 細分割数: 道路の細分割数) -> Self {
        Self {
            全幅, 散布除外バッファ, 細分割数
        }
    }

    /// @explain @coupled 受け継ぐ道路が無いところへ新しい道を始めるときの設定。全幅8メートル・散布除外バッファ14メートル・細分割数80であり、ブラウザ版の `チャンクの道路の既定の設定` と同じである。
    pub fn 新しい道の既定の設定() -> Self {
        let 全幅 = 道路の全幅::try_new(メートル::new(8.0)).unwrap_or_else(|エラー| panic!("既定の道路の全幅の定数が検査を通らなかった: {エラー}"));
        let バッファ = 散布除外バッファ::try_new(メートル::new(14.0)).unwrap_or_else(|エラー| panic!("既定の散布除外バッファの定数が検査を通らなかった: {エラー}"));
        let 細分割数 = 道路の細分割数::try_new(80).unwrap_or_else(|エラー| panic!("既定の道路の細分割数の定数が検査を通らなかった: {エラー}"));
        Self::new(全幅, バッファ, 細分割数)
    }

    pub fn 全幅(&self) -> 道路の全幅 {
        self.全幅
    }

    pub fn 散布除外バッファ(&self) -> 散布除外バッファ {
        self.散布除外バッファ
    }

    pub fn 細分割数(&self) -> 道路の細分割数 {
        self.細分割数
    }

    #[must_use]
    pub fn with全幅(self, 全幅: 道路の全幅) -> Self {
        Self { 全幅, ..self }
    }

    #[must_use]
    pub fn with散布除外バッファ(self, 散布除外バッファ: 散布除外バッファ) -> Self {
        Self { 散布除外バッファ, ..self }
    }

    #[must_use]
    pub fn with細分割数(self, 細分割数: 道路の細分割数) -> Self {
        Self { 細分割数, ..self }
    }
}
