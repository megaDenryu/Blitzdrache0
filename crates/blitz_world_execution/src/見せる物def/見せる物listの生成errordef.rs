//! 見せる物の並びを作るときに断る理由。

use super::見せる物の名前;

/// 見せる物の並びを作れない理由。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 見せる物Listの生成Error {
    /// 並びの中で、同じ名前の見せる物が2つある。
    #[error("見せる物の名前が重なっている: {}", .物の名前.名前())]
    物の名前の重複 {
        /// 2回以上使われた見せる物の名前。
        物の名前: 見せる物の名前,
    },
}

impl blitz_design::M不変Data for 見せる物Listの生成Error {}
impl blitz_design::MValueObject for 見せる物Listの生成Error {}
