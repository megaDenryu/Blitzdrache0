//! 器官の定義。

use std::sync::Arc;

use blitz_design::M不変Data;

use super::{共有される器官の絵, 器官の絵};
use crate::幾何::角;

/// 器官の定義とは、茎に付ける1つの器官の、器官の絵・茎の接線からの向き・開く時間・遅れのことである。JS の `器官(絵の名前, 定義)` に当たる。
/// 器官の絵は名前の表で引かず、種類ごとの型の値を直に持つ。種類ごとの大きさなどは、その型のフィールドである。
#[derive(Debug, Clone)]
pub struct 器官の定義 {
    絵: Arc<共有される器官の絵>,
    相対の向き: 角,
    開く時間: f64,
    遅れ: f64,
}

impl M不変Data for 器官の定義 {}

impl 器官の定義 {
    /// 器官の絵から作る。向きは茎の接線と同じ、開く時間は0.3、遅れは0である。
    pub fn from絵(絵: impl 器官の絵 + 'static) -> Self {
        Self {
            絵: Arc::new(共有される器官の絵::from絵(絵)),
            相対の向き: 角::fromラジアン(0.0),
            開く時間: 0.3,
            遅れ: 0.0,
        }
    }

    /// 茎の接線からの向きを決めた器官の定義。
    #[must_use]
    pub fn with相対の向き(mut self, 相対の向き: 角) -> Self {
        self.相対の向き = 相対の向き;
        self
    }

    /// 開き切るまでの時間(基準の長さぶんの茎が伸びる時間を1とする)を決めた器官の定義。
    #[must_use]
    pub fn with開く時間(mut self, 開く時間: f64) -> Self {
        self.開く時間 = 開く時間;
        self
    }

    /// 開き始める時刻の遅れを決めた器官の定義。
    #[must_use]
    pub fn with遅れ(mut self, 遅れ: f64) -> Self {
        self.遅れ = 遅れ;
        self
    }

    /// 器官の絵。
    pub(super) fn 絵(&self) -> &Arc<共有される器官の絵> {
        &self.絵
    }

    /// 茎の接線からの向き。
    pub const fn 相対の向き(&self) -> 角 {
        self.相対の向き
    }

    /// 開き切るまでの時間。
    pub const fn 開く時間(&self) -> f64 {
        self.開く時間
    }

    /// 開き始める時刻の遅れ。
    pub const fn 遅れ(&self) -> f64 {
        self.遅れ
    }
}
