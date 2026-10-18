//! ラグランジュ乗数を無次元の比で伸ばす操作が拒む入力。

use thiserror::Error;

/// 比で伸ばす操作の失敗。比は有限でなければならない。
#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum ラグランジュ乗数の比で伸ばすError {
    #[error("乗数を伸ばす比が有限でない(指定値: {指定値})")]
    比が非有限 { 指定値: f32 },
}
