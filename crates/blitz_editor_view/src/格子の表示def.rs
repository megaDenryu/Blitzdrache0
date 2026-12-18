//! @explain @purpose @contract @see 格子の表示: シーンビューに床の格子と、格子の面に乗る2本の軸の線を出すか隠すか(説明書「3.9 シーンビューごとの設定」「3.13 床の格子と軸の目印」)。
//! シーンビューごとの状態であり、層6のシーンビューが持つ。既定は出す。保存しない。保存すると利用者ごとの設定の開発バージョンを上げることになり、前の開発バージョンの設定(パネルの並べ方)を断って捨てるためである。
//! 層4に置くのは、シーンビューの右上の「格子」のボタンが、押されている見た目と押したときに選ぶ表示を、この値から決めるためである。
//! 参照: `_doc/設計/モデル編集のパネルの層の並べ替えと見せ方/任務B2の設計.md` の判断1と2節の表。

use blitz_design::{MValueObject, M不変Data};

/// @explain 格子の表示とは、シーンビューに床の格子と軸の線を出すか隠すかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum 格子の表示 {
    /// @explain @contract 出す。既定である。
    #[default]
    出す,
    隠す,
}

impl M不変Data for 格子の表示 {}
impl MValueObject for 格子の表示 {}

impl 格子の表示 {
    /// @explain @purpose 反対の表示。出すなら隠す、隠すなら出す。「格子」のボタンを押したときに選ぶ表示である。
    #[must_use]
    pub fn 反対の表示(self) -> Self {
        match self {
            Self::出す => Self::隠す,
            Self::隠す => Self::出す,
        }
    }
}
