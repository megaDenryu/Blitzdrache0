//! @contract 見せる物の一覧を作るときに断る理由。

use super::見せる物の名前;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 見せる物Listの生成Error {
    #[error("見せる物の名前が重なっている: {}", .物の名前.名前())]
    物の名前の重複 {
        物の名前: 見せる物の名前,
    },
}

impl blitz_design::M不変Data for 見せる物Listの生成Error {}
impl blitz_design::MValueObject for 見せる物Listの生成Error {}
