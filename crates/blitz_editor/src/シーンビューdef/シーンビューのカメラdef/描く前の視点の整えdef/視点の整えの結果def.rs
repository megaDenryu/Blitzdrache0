//! @explain @purpose 視点の整えResult: 描く前の視点の整えが描画1回に1度答える、整えた帰結の区別。呼び出し側は、視点が求める次の描画をこの値から読む。

use std::time::Instant;

use blitz_design::MResult;

use crate::再描画の予定def::視点が求める描画;

/// @explain 視点の整えResultとは、描く前に視点を整えた帰結が、移動キーを押しているので描き続けるか、注視点の印を消す時刻に描くか、視点の側からは描画を求めないかのどれかであることを表す区別のことである。
pub(crate) enum 視点の整えResult {
    移動キーを押していて描き続ける,
    印を消す時刻に描く(Instant),
    描画を求めない,
}

impl MResult for 視点の整えResult {}

impl 視点の整えResult {
    pub(crate) fn 求める描画(&self) -> 視点が求める描画 {
        match self {
            Self::移動キーを押していて描き続ける => 視点が求める描画::描き続ける,
            Self::印を消す時刻に描く(時刻) => 視点が求める描画::時刻に描く(*時刻),
            Self::描画を求めない => 視点が求める描画::求めない,
        }
    }
}
