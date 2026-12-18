// @explain @coupled 欄の値の置き換えError: ゲームのコンポーネントの欄の値を、欄の名前を書き換えて置き換えられなかった理由。どちらも、置き換えると値を黙って失うか、無い値を移すことになるので断る。
// ゲームの値の編集が、コンポーネントを足して `ゲームの値の編集の適用Error` へ移す。

use blitz_design::{MValueObject, M不変Data};
use blitz_game_catalog::欄の名前;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub(crate) enum 欄の値の置き換えError {
    #[error("保存してある名前の欄 {} の値が無い", .欄.as文字列())]
    欄の値が無い { 欄: 欄の名前 }, // 保存してある名前
    #[error("書き換える先の名前の欄 {} の値がすでにある", .欄.as文字列())]
    同じ名前の欄の値がある { 欄: 欄の名前 }, // 書き換える先の今の名前
}

impl M不変Data for 欄の値の置き換えError {}
impl MValueObject for 欄の値の置き換えError {}
