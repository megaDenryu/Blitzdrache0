//! 付くもの。

use blitz_design::M不変Data;

use super::{器官の付き方, 器官の定義, 子の茎の出し方, 茎の定義};

/// 付ける茎とは、親の茎の上の位置から出す子の茎の定義のことである。付け根(親の茎の上の位置0〜1)・出し方・茎の定義を持つ。
#[derive(Debug, Clone)]
pub struct 付ける茎 {
    付け根: f64,
    出し方: 子の茎の出し方,
    茎: 茎の定義,
}

impl M不変Data for 付ける茎 {}

impl 付ける茎 {
    /// 付け根と出し方と茎の定義から作る。
    pub const fn from付け根と出し方と茎(付け根: f64, 出し方: 子の茎の出し方, 茎: 茎の定義) -> Self {
        Self { 付け根, 出し方, 茎 }
    }

    /// 親の茎の上の位置(0〜1)。
    pub const fn 付け根(&self) -> f64 {
        self.付け根
    }

    /// 子の茎の出し方。
    pub const fn 出し方(&self) -> 子の茎の出し方 {
        self.出し方
    }

    /// 子の茎の定義。
    pub const fn 茎(&self) -> &茎の定義 {
        &self.茎
    }
}

/// 付ける器官とは、茎に付ける器官の定義と、その付き方のことである。
#[derive(Debug, Clone)]
pub struct 付ける器官 {
    付き方: 器官の付き方,
    器官: 器官の定義,
}

impl M不変Data for 付ける器官 {}

impl 付ける器官 {
    /// 付き方と器官の定義から作る。
    pub const fn from付き方と器官(付き方: 器官の付き方, 器官: 器官の定義) -> Self {
        Self { 付き方, 器官 }
    }

    /// 器官の付き方。
    pub const fn 付き方(&self) -> 器官の付き方 {
        self.付き方
    }

    /// 器官の定義。
    pub const fn 器官(&self) -> &器官の定義 {
        &self.器官
    }
}

/// 付くものとは、茎に付く子の茎か器官のことである。JS の茎の定義の `付くもの` の1件に当たる。
#[derive(Debug, Clone)]
pub enum 付くもの {
    /// 子の茎。
    茎(付ける茎),
    /// 器官。
    器官(付ける器官),
}

impl M不変Data for 付くもの {}
