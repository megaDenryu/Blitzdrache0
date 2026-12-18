//! @explain @contract @see UVの選び方: UV のパネルのクリックや矩形選択で、島ごとに選ぶか、面の角ごとに選ぶかの区別。島が既定であり、面の角は別の選び方である(作戦の決め4)。

use blitz_design::{MValueObject, M不変Data};

/// @proof UVの選び方とは、UV のパネルでクリックまたは矩形で囲んだときに、拾った面の角を含む UV のつながりの島の全部の面の角を選ぶか、拾った面の角だけを選ぶかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum UVの選び方 {
    #[default]
    島, // 拾った面の角を含む UV のつながりの島の、全部の面の角を選ぶ
    面の角, // 拾った面の角を選ぶ。クリックでは、拾った面の角と同じ頂点で同じ UV の位置にある面の角もまとめて選ぶ
}

impl M不変Data for UVの選び方 {}
impl MValueObject for UVの選び方 {}

impl UVの選び方 {
    /// @explain 全部の選び方。上部ツールバーに選択ボタンを並べる順である。
    pub(crate) const 全部: [Self; 2] = [Self::島, Self::面の角];

    pub(crate) fn ボタンの文字(self) -> &'static str {
        match self {
            Self::島 => "島で選ぶ",
            Self::面の角 => "面の角で選ぶ",
        }
    }
}
