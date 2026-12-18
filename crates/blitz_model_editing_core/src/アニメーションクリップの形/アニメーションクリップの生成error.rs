//! @explain アニメーションクリップの生成Error: 渡した値で、アニメーションクリップの不変条件を満たせない理由。

use blitz_design::{MValueObject, M不変Data};

use super::キーフレームの指定;

/// @explain @contract アニメーションクリップの生成Errorとは、渡した値で、アニメーションクリップの不変条件(どのキーフレームの時刻も判断4の範囲にある)を満たせない理由のことである。範囲は、ループしない動きは0以上で長さ以下、ループする動きは0以上で長さ未満である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum アニメーションクリップの生成Error {
    #[error("時刻{}のキーフレームが、アニメーションクリップの長さとループするかから決まる範囲の外にある", .キーフレーム.時刻().toタイムラインの時間差().フリック数())]
    キーフレームの時刻が範囲の外 {
        /// @explain 範囲の外にあった最初のキーフレーム。
        キーフレーム: キーフレームの指定,
    },
}

impl M不変Data for アニメーションクリップの生成Error {}
impl MValueObject for アニメーションクリップの生成Error {}
