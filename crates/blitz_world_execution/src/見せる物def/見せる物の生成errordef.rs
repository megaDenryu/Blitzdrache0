//! 見せる物を作るときに断る理由。

use crate::見せる欄def::見せる欄の名前;
use super::見せる物の名前;

/// 見せる物を作れない理由。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 見せる物の生成Error {
    /// 1つの見せる物の中で、同じ名前の欄が2つある。
    #[error("見せる物 {} の中で欄の名前が重なっている: {}", .物の名前.名前(), .欄の名前.名前())]
    欄の名前の重複 {
        /// 欄が重なった見せる物の名前。
        物の名前: 見せる物の名前,
        /// 2回以上使われた欄の名前。
        欄の名前: 見せる欄の名前,
    },
}

impl blitz_design::M不変Data for 見せる物の生成Error {}
