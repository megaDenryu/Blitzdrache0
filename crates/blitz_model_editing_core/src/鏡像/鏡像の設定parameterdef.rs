//! 鏡像の設定Parameter: 鏡像の設定を作る前の、範囲を確認していない値の組。

use blitz_design::{MParameter, MValueObject, M不変Data};
use blitz_editor_core::座標軸;
use blitz_math::メートル;

use super::残す側;

/// 鏡像の設定Parameterとは、鏡像の設定を作るために渡す、軸・鏡の面の位置・継ぎ目をつなぐか・許容の幅・鏡の面を超えないか・残す側の組のことである。面の位置と許容の幅はまだ確認しておらず、鏡像の設定を作るときに確認する。
/// 既定の値は、軸が X、面の位置が 0 メートル、継ぎ目をつなぐが真、許容の幅が 0.001 メートル、鏡の面を超えないが真、残す側が正の側である。新しい鏡像の層の初めの値は、既定の値の残す側を入力から決めた側へ置き換えたものである。`with〜` で1項目ずつ置き換える。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 鏡像の設定Parameter {
    軸: 座標軸,
    面の位置: メートル,
    継ぎ目をつなぐか: bool,
    許容の幅: メートル,
    鏡の面を超えないか: bool,
    残す側: 残す側,
}

impl M不変Data for 鏡像の設定Parameter {}
impl MValueObject for 鏡像の設定Parameter {}
impl MParameter for 鏡像の設定Parameter {}

impl Default for 鏡像の設定Parameter {
    fn default() -> Self {
        Self {
            軸: 座標軸::X,
            面の位置: メートル::new(0.0),
            継ぎ目をつなぐか: true,
            許容の幅: メートル::new(0.001),
            鏡の面を超えないか: true,
            残す側: 残す側::正の側,
        }
    }
}

impl 鏡像の設定Parameter {
    /// 軸を置き換えた材料。
    #[must_use]
    pub fn with軸(self, 軸: 座標軸) -> Self {
        Self { 軸, ..self }
    }

    /// 鏡の面の位置を置き換えた材料。
    #[must_use]
    pub fn with面の位置(self, 面の位置: メートル) -> Self {
        Self { 面の位置, ..self }
    }

    /// 継ぎ目をつなぐかを置き換えた材料。
    #[must_use]
    pub fn with継ぎ目をつなぐか(self, 継ぎ目をつなぐか: bool) -> Self {
        Self { 継ぎ目をつなぐか, ..self }
    }

    /// 許容の幅を置き換えた材料。
    #[must_use]
    pub fn with許容の幅(self, 許容の幅: メートル) -> Self {
        Self { 許容の幅, ..self }
    }

    /// 鏡の面を超えないかを置き換えた材料。
    #[must_use]
    pub fn with鏡の面を超えないか(self, 鏡の面を超えないか: bool) -> Self {
        Self { 鏡の面を超えないか, ..self }
    }

    /// 残す側を置き換えた材料。
    #[must_use]
    pub fn with残す側(self, 残す側: 残す側) -> Self {
        Self { 残す側, ..self }
    }

    /// 鏡の面の法線の軸。
    pub fn 軸(&self) -> 座標軸 {
        self.軸
    }

    /// 鏡の面の、軸の上での位置。
    pub fn 面の位置(&self) -> メートル {
        self.面の位置
    }

    /// 継ぎ目をつなぐか。
    pub fn 継ぎ目をつなぐか(&self) -> bool {
        self.継ぎ目をつなぐか
    }

    /// 継ぎ目をつなぐときの許容の幅。
    pub fn 許容の幅(&self) -> メートル {
        self.許容の幅
    }

    /// 鏡の面を超えないか。
    pub fn 鏡の面を超えないか(&self) -> bool {
        self.鏡の面を超えないか
    }

    /// 鏡の面を超えないときに残す側。
    pub fn 残す側(&self) -> 残す側 {
        self.残す側
    }
}
