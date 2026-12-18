//! @explain スキンウェイトを塗るか自動で付けるコマンドを受け付けられない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::{層の識別子, 骨の識別子};

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum スキンウェイトのコマンドの確認Error {
    #[error("層{}はスキンの層でない(スキンウェイトを編集できるのはスキンの層だけである)", .層.番号())]
    名指した層がスキンの層でない {
        層: 層の識別子,
    },
    #[error("層{}の結果のメッシュに無い頂点を塗ろうとした", .層.番号())]
    スキンの層の結果に無い頂点を塗ろうとした {
        層: 層の識別子,
    },
    #[error("骨格に骨が無いので、スキンウェイトを自動で付けられない")]
    骨が無いので自動で付けられない,
    #[error("骨{}は骨格に無い", .骨.番号())]
    モデルの骨格に無い骨 {
        骨: 骨の識別子,
    },
}

impl M不変Data for スキンウェイトのコマンドの確認Error {}
impl MValueObject for スキンウェイトのコマンドの確認Error {}
