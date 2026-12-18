//! @explain キーフレームの移動Error: チャンネルの中のキーフレームを同じ時間差だけ動かせない理由。動かしてもキーフレームの数は変わらないので、チャンネルの生成Error と違い、キーフレームが無い理由を持たない。

use blitz_design::{MValueObject, M不変Data};

use super::アニメーションクリップの中の時刻;

// @explain キーフレームの移動Errorとは、チャンネルの中のキーフレームを同じ時間差だけ動かした先が、同じチャンネルの動かさないキーフレームの時刻と重なるために動かせない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(crate) enum キーフレームの移動Error {
    #[error("キーフレームを動かした先の時刻{}に、同じチャンネルのキーフレームが重なる", .時刻.toタイムラインの時間差().フリック数())]
    動かした先が重なる { 時刻: アニメーションクリップの中の時刻 },
}

impl M不変Data for キーフレームの移動Error {}
impl MValueObject for キーフレームの移動Error {}
