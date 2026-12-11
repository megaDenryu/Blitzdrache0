//! チャンネルの生成Error: キーフレームの列を、チャンネルにできない理由。

use blitz_design::{MValueObject, M不変Data};

use super::アニメーションクリップの中の時刻;

/// チャンネルの生成Errorとは、キーフレームの列が、チャンネルの不変条件(キーフレームを1つ以上持ち、時刻が全部違う)を破っている理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum チャンネルの生成Error {
    /// キーフレームが1つも無い。
    #[error("チャンネルはキーフレームを1つ以上持たなければならない")]
    キーフレームが無い,
    /// 同じ時刻のキーフレームが2つ以上ある。
    #[error("時刻{}のキーフレームが2つ以上ある", .時刻.toタイムラインの時間差().フリック数())]
    時刻が重なる {
        /// 重なった時刻。
        時刻: アニメーションクリップの中の時刻,
    },
}

impl M不変Data for チャンネルの生成Error {}
impl MValueObject for チャンネルの生成Error {}
