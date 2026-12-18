//! @explain UV を投影するか動かすコマンドを受け付けられない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::層の識別子;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum UVのコマンドの確認Error {
    #[error("層{}は UV の層でない(UV を投影したり動かしたりできるのは UV の層だけである)", .層.番号())]
    名指した層がUVの層でない {
        層: 層の識別子,
    },
    #[error("層{}の結果のメッシュに無い面の角の UV を動かそうとした", .層.番号())]
    UVの層の結果に無い面の角を動かそうとした {
        層: 層の識別子,
    },
    #[error("層{}で、UV を置いていない面の角を動かそうとした", .層.番号())]
    未設定のUVを動かそうとした {
        層: 層の識別子,
    },
    /// @contract UV の移動量が零である。移動量が零の操作はコマンドにしない。
    #[error("UV の移動量が零なので、UV を動かさない")]
    UVの移動量が零,
    #[error("層{}で、動かした UV の成分が有限でない", .層.番号())]
    動かしたUVが有限でない {
        層: 層の識別子,
    },
    #[error("動かす面の角が1つも無い")]
    動かす面の角が無い,
}

impl M不変Data for UVのコマンドの確認Error {}
impl MValueObject for UVのコマンドの確認Error {}
