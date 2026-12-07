//! モデル全体の値の生成Error: 3つの部品(モデルの骨格・名前付きの画像Map・材質Map)から、モデル全体の値を作れない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::{材質の識別子, 画像の識別子};

/// モデル全体の値の生成Errorとは、渡した部品から、モデル全体の値を作れない理由のことである。不変条件は、材質が名前付きの画像Mapに無い画像を指さないことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum モデル全体の値の生成Error {
    /// 材質が、基本色の画像として名前付きの画像Mapに無い画像を指している。
    #[error("材質{}が、登録されていない画像{}を基本色の画像として指している", .材質.番号(), .画像.番号())]
    材質が名前付きの画像Mapに無い画像を指している {
        /// 材質の識別子。
        材質: 材質の識別子,
        /// 名前付きの画像Mapに無い画像の識別子。
        画像: 画像の識別子,
    },
}

impl M不変Data for モデル全体の値の生成Error {}
impl MValueObject for モデル全体の値の生成Error {}
