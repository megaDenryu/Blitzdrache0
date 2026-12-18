//! @purpose @explain 測ったフレーム: 計測の対象にした1フレームの経過ミリ秒と、そのフレームが共有のベイクを含むかのフラグの組。
//!
//! レンダラーの標本の型はレンダラーの外では作れないため、エディターは標本をこの値へ移してから集計する。レンダラーを借りない場所でもこの値を作れる。

use blitz_design::{MValueObject, M不変Data};
use blitz_render::{フレームのGPU時間の標本, 共有のベイクの有無};

/// @explain @contract 測ったフレームとは、計測の対象にした1フレームの経過ミリ秒と、共有のベイクのフラグの組のことである。経過ミリ秒は確認前の生の値であり、有限で負でないかは集計のときに確認する。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 測ったフレーム {
    経過ミリ秒: f64,
    共有のベイクの有無: 共有のベイクの有無,
}

impl M不変Data for 測ったフレーム {}
impl MValueObject for 測ったフレーム {}

impl 測ったフレーム {
    pub(super) fn new(経過ミリ秒: f64, 共有のベイクの有無: 共有のベイクの有無) -> Self {
        Self { 経過ミリ秒, 共有のベイクの有無 }
    }

    pub(super) fn from標本(標本: フレームのGPU時間の標本) -> Self {
        Self::new(標本.経過ミリ秒(), 標本.共有のベイクの有無())
    }

    pub(super) fn 経過ミリ秒(&self) -> f64 {
        self.経過ミリ秒
    }

    pub(super) fn 共有のベイクの有無(&self) -> 共有のベイクの有無 {
        self.共有のベイクの有無
    }
}
