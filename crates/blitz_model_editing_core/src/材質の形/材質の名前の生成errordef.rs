//! 材質の名前の生成Error: 渡した文字列が、材質の名前として使えない理由。

use blitz_design::{MValueObject, M不変Data};

/// 材質の名前の生成Errorとは、渡した文字列が、材質の名前として使えない理由のことである。材質の名前は、空でなく、64文字以下で、制御文字を含まない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 材質の名前の生成Error {
    /// 空の文字列である。
    #[error("材質の名前が空である")]
    空である,
    /// 文字数が上限を超える。
    #[error("材質の名前が長すぎる(渡した文字数は{文字数}、上限は{上限})")]
    長すぎる {
        /// 渡した文字数。
        文字数: usize,
        /// 文字数の上限。
        上限: usize,
    },
    /// 制御文字を含む。
    #[error("材質の名前が制御文字を含む")]
    制御文字を含む,
}

impl M不変Data for 材質の名前の生成Error {}
impl MValueObject for 材質の名前の生成Error {}
