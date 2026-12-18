//! @explain 参加する2点の添字を持つ距離拘束。`距離拘束の引数`が持たない参加点の添字を足したものであり、拘束グラフの拘束一覧の1件である。

use super::error::拘束グラフの生成Error;
use super::点添字def::点添字;
use crate::xpbd::距離拘束の引数;

/// @contract 拘束グラフの1本の距離拘束。第1の点と第2の点は別の点でなければならない。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 添字付き距離拘束 {
    pub 第1の点: 点添字,
    pub 第2の点: 点添字,
    pub 引数: 距離拘束の引数,
}

impl 添字付き距離拘束 {
    /// @contract @purpose 同じ点を結ぶ拘束は型付きエラーで拒む。距離が常に0で向きが定まらず、反復の中で無言に無視され続けるためである。
    pub fn try_new(a: 点添字, b: 点添字, 引数: 距離拘束の引数) -> Result<Self, 拘束グラフの生成Error> {
        if a == b {
            return Err(拘束グラフの生成Error::同じ点を結ぶ拘束 { 点: a });
        }
        Ok(Self { 第1の点: a, 第2の点: b, 引数 })
    }

    /// @explain その点がこの拘束のどちら側かを答える。どちらでもなければ`None`である。
    pub fn 側(&self, 点: 点添字) -> Option<super::adjacency::隣接の側> {
        if 点 == self.第1の点 {
            Some(super::adjacency::隣接の側::A)
        } else if 点 == self.第2の点 {
            Some(super::adjacency::隣接の側::B)
        } else {
            None
        }
    }
}
