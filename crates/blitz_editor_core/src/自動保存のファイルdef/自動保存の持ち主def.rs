//! 自動保存のファイルをこの起動が消せるかの区別。プロジェクトフォルダーの排他とは別の値である。
use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 自動保存の持ち主 {
    この起動,
    ほかの起動,
}
impl M不変Data for 自動保存の持ち主 {}
impl MValueObject for 自動保存の持ち主 {}
