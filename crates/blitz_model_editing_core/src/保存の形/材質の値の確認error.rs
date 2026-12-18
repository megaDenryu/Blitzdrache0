//! @explain 保存の形から、材質Mapの値を読み込めない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::{利用者が付ける名前の生成Error, 材質の係数の生成Error, 線形の色の生成Error};

/// @explain 材質の値の確認Errorとは、保存の形にある材質の識別子・名前・基本色・粗さ・金属度が、材質Mapの条件を満たさない理由のことである。材質が指す画像が名前付きの画像Mapにあるかは、モデル全体の値を作るときに確認する。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum 材質の値の確認Error {
    #[error("材質の識別子{材質}が重複している")]
    識別子が重なる {
        材質: u32,
    },
    #[error("材質の識別子{材質}が、次に発行する識別子{次に発行する識別子}以上である")]
    識別子が次に発行する識別子以上 {
        材質: u32,
        次に発行する識別子: u32,
    },
    /// @explain 材質の名前が、空か長すぎるか制御文字を含む。
    #[error("材質の名前が使えない: {0}")]
    名前が使えない(利用者が付ける名前の生成Error),
    /// @explain 基本色の成分が、0以上1以下の有限値でない。
    #[error("材質の基本色が使えない: {0}")]
    基本色が使えない(#[from] 線形の色の生成Error),
    /// @explain 粗さか金属度が、0以上1以下の有限値でない。
    #[error("材質の係数が使えない: {0}")]
    係数が使えない(#[from] 材質の係数の生成Error),
}

impl M不変Data for 材質の値の確認Error {}
impl MValueObject for 材質の値の確認Error {}
