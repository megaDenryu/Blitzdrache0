//! アニメーションクリップの長さの生成Error: 渡した時間差を、アニメーションクリップの長さにできない理由。

use blitz_design::{MValueObject, M不変Data};

use super::アニメーションクリップの中の時刻;

/// アニメーションクリップの長さの生成Errorとは、渡した時間差を、アニメーションクリップの長さ(0より大きい時間差)にできない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum アニメーションクリップの長さの生成Error {
    /// 時間差が0以下である。
    #[error("アニメーションクリップの長さは0より大きくなければならない(渡したのは{}フリック)", .長さ.toタイムラインの時間差().フリック数())]
    長さが正でない {
        /// 渡した時間差。
        長さ: アニメーションクリップの中の時刻,
    },
}

impl M不変Data for アニメーションクリップの長さの生成Error {}
impl MValueObject for アニメーションクリップの長さの生成Error {}
