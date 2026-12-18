//! @contract 見せる物を作るときに断る理由。

use crate::見せる欄def::見せる欄の指し先;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 見せる物の生成Error {
    #[error("見せる物 {} の中で欄の名前が重なっている: {}", .指し先.物の名前().名前(), .指し先.欄の名前().名前())]
    欄の名前の重複 {
        指し先: 見せる欄の指し先,
    },
}

impl blitz_design::M不変Data for 見せる物の生成Error {}
impl blitz_design::MValueObject for 見せる物の生成Error {}
