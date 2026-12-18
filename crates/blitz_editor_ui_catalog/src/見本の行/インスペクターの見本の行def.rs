//! @explain @see インスペクターの見本の行: インスペクターの見本の節の行。ゲームオブジェクトのインスペクターを1つ描いた見本を、1つの行で見せる。
//! 見本はデザインで分岐せず、同じ中身を標準とミュシャ風の両方のデザインで描くために置く。ふだんの列にだけ置く。
//! 参照: `_doc/設計/インスペクターの見本を2方向で描く実装の設計.md` の3節と5節。

use blitz_design::{MValueObject, M不変Data};

use super::選択肢の一覧を宣言するマクロ::選択肢の一覧を宣言する;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum インスペクターの見本の行 {
    扉を選んだインスペクター,
}
impl M不変Data for インスペクターの見本の行 {}
impl MValueObject for インスペクターの見本の行 {}

選択肢の一覧を宣言する! {
    インスペクターの見本の行 {
        扉を選んだインスペクター
    }
}
