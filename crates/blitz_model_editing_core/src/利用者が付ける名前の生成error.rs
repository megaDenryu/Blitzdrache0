//! 利用者が付ける名前の生成Error: 渡した文字列が、利用者が付ける名前として使えない理由。

use blitz_design::{MValueObject, M不変Data};

/// 利用者が付ける名前の生成Errorとは、渡した文字列が、画像・材質・シェイプキー・グループの名前として使えない理由のことである。名前は、空でなく、64文字以下で、制御文字を含まない。どの名前の失敗かは、呼ぶ側が返す失敗の型の選択肢で区別する。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 利用者が付ける名前の生成Error {
    /// 空の文字列である。
    #[error("名前が空である")]
    空である,
    /// 文字数が上限を超える。
    #[error("名前が長すぎる(渡した文字数は{文字数}、上限は{上限})")]
    長すぎる {
        /// 渡した文字数。
        文字数: usize,
        /// 文字数の上限。
        上限: usize,
    },
    /// 制御文字を含む。
    #[error("名前が制御文字を含む")]
    制御文字を含む,
}

impl M不変Data for 利用者が付ける名前の生成Error {}
impl MValueObject for 利用者が付ける名前の生成Error {}
