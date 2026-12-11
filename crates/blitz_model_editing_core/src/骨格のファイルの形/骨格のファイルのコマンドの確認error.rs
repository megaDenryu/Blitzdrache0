//! 骨格のファイルのコマンドの確認Error: 骨格のファイルのコマンドを受け付けられない理由。骨のコマンドの理由とアニメーションクリップのコマンドの理由のどちらかである。

use blitz_design::{MValueObject, M不変Data};

use super::{アニメーションクリップのコマンドの確認Error, モデルの骨格のコマンドの確認Error};

/// 骨格のファイルのコマンドの確認Errorとは、骨格のファイルのコマンドを受け付けられない理由を、モデルの骨格を変えるコマンドの理由か、アニメーションクリップを変えるコマンドの理由かで分けたもののことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 骨格のファイルのコマンドの確認Error {
    /// モデルの骨格を変えるコマンドを受け付けられない。
    #[error(transparent)]
    モデルの骨格(#[from] モデルの骨格のコマンドの確認Error),
    /// アニメーションクリップを変えるコマンドを受け付けられない。
    #[error(transparent)]
    アニメーションクリップ(#[from] アニメーションクリップのコマンドの確認Error),
}

impl M不変Data for 骨格のファイルのコマンドの確認Error {}
impl MValueObject for 骨格のファイルのコマンドの確認Error {}
