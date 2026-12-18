//! @explain 太陽天頂区間の回帰テストが共有する準備。区間の数を指定した刻みの設定と、天頂余弦から区間識別を求める関数を持つ。

#![allow(clippy::unwrap_used)]

use std::num::NonZeroU16;

use blitz_render::atmosphere::天頂余弦;

use crate::sky::{太陽天頂区間, 間引きの刻みの設定};

impl 間引きの刻みの設定 {
    pub(crate) fn fromテスト用の区間の数(区間の数: u16) -> Self {
        Self::new(NonZeroU16::new(区間の数).unwrap())
    }
}

pub(crate) fn from天頂余弦の値(値: f32) -> 天頂余弦 {
    天頂余弦::try_new(値).unwrap()
}

pub(crate) fn calc区間識別(天頂余弦: f32, 区間の数: u16) -> u16 {
    太陽天頂区間::属する区間(from天頂余弦の値(天頂余弦), 間引きの刻みの設定::fromテスト用の区間の数(区間の数)).区間識別()
}
