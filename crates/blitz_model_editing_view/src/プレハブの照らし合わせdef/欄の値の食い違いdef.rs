//! @explain @see 欄の値の食い違い: プレハブに保存してあるゲームのコンポーネントの欄の値1つが、目録の欄の記述に合わないこと。範囲の外・選択肢に無い・種類が合わない(判断11の「エラーとして示す」)の3つを、判定で見分ける。
//! 欄は、保存してある欄の名前(旧名で保存してあれば旧名)で持つ。保存してある値を指すためである。

use blitz_design::{MValueObject, M不変Data};
use blitz_game_catalog::{ゲームのコンポーネントの不変の識別子, 欄の値の判定Result, 欄の名前};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 欄の値の食い違い {
    コンポーネント: ゲームのコンポーネントの不変の識別子,
    欄: 欄の名前,             // 保存してある欄の名前
    判定: 欄の値の判定Result, // 合う以外
}

impl M不変Data for 欄の値の食い違い {}
impl MValueObject for 欄の値の食い違い {}

impl 欄の値の食い違い {
    pub(super) fn fromコンポーネントと欄と判定(コンポーネント: ゲームのコンポーネントの不変の識別子, 欄: 欄の名前, 判定: 欄の値の判定Result) -> Self {
        Self { コンポーネント, 欄, 判定 }
    }

    pub(crate) fn コンポーネント(&self) -> &ゲームのコンポーネントの不変の識別子 {
        &self.コンポーネント
    }

    pub(crate) fn 欄(&self) -> &欄の名前 {
        &self.欄
    }

    pub(crate) fn 判定(&self) -> 欄の値の判定Result {
        self.判定
    }
}
