//! @explain キーフレームの書き換えError: キーフレームを消す・動かす・補間Kindを変える書き換えを、アニメーションクリップのチャンネルへ当てられない理由。

use blitz_design::{MValueObject, M不変Data};

use super::キーフレームの指定;

/// @explain キーフレームの書き換えErrorとは、名指したキーフレームを消す・動かす・補間Kindを変える書き換えを、チャンネルへ当てられない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum キーフレームの書き換えError {
    #[error("時刻{}のキーフレームが無い", .キーフレーム.時刻().toタイムラインの時間差().フリック数())]
    キーフレームが無い {
        キーフレーム: キーフレームの指定,
    },
    /// @explain 動かした先が、同じチャンネルのほかのキーフレームの時刻と重なる。
    #[error("キーフレームを動かした先の時刻{}に、同じチャンネルのキーフレームが重なる", .重なった先.時刻().toタイムラインの時間差().フリック数())]
    動かした先が重なる {
        重なった先: キーフレームの指定,
    },
}

impl M不変Data for キーフレームの書き換えError {}
impl MValueObject for キーフレームの書き換えError {}
