//! 映す範囲の縦の長さを作れない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

/// 映す範囲の縦の長さの生成で拒む理由。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub(crate) enum 映す範囲の縦の長さの生成Error {
    #[error("映す範囲の縦の長さ{}メートルが有限の正の長さでない", .長さ.値())]
    有限の正の長さでない { 長さ: メートル }, // 縦の長さは画面に映す範囲であり、0以下や無限では範囲が定まらない
}

impl M不変Data for 映す範囲の縦の長さの生成Error {}
impl MValueObject for 映す範囲の縦の長さの生成Error {}
