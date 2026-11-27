//! 経過秒と場面の揺れ。

use blitz_design::{MValueObject, M不変Data};

/// 経過秒とは、揺れの計算に使う、ページが始まってからの秒数のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 経過秒 {
    値: f64,
}

impl M不変Data for 経過秒 {}
impl MValueObject for 経過秒 {}

impl 経過秒 {
    /// 秒数から作る。
    pub const fn from値(値: f64) -> Self {
        Self { 値 }
    }

    /// 秒数。
    pub const fn 値(&self) -> f64 {
        self.値
    }
}

/// 場面の揺れとは、場面の茎を風で揺らすか止めるかの指定のことである。JS の `render(ctx, 割合, 経過秒, 揺らすか)` の `経過秒` と `揺らすか` に当たる。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 場面の揺れ {
    /// 揺らさない。茎の曲線は配置したままである。
    揺らさない,
    /// 経過秒の位置で揺らす。
    経過秒で揺らす(経過秒),
}

impl M不変Data for 場面の揺れ {}
impl MValueObject for 場面の揺れ {}
