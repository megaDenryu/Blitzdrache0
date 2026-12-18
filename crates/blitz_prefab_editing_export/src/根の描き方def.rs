//! @explain 根の描き方: 置き方の計画が根の先行順に持つ、根1つと、その根に属する形の描き方の列。根の列の書き出しと描く物の組み立てが読む。

use blitz_design::{MValueObject, M不変Data};

use crate::形の描き方def::形の描き方;
use crate::計画の根def::計画の根;

// @proof 根の描き方とは、計画の根1つと、その根に属する形の描き方を、まとめる形(先行順)・インスタンスで描く形(形の鍵の順)・スキンの形(先行順)の順に並べた列の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 根の描き方 {
    根: 計画の根,
    描き方list: Vec<形の描き方>,
}

impl M不変Data for 根の描き方 {}
impl MValueObject for 根の描き方 {}

impl 根の描き方 {
    pub(crate) fn from根と描き方list(根: 計画の根, 描き方list: Vec<形の描き方>) -> Self {
        Self { 根, 描き方list }
    }

    // @explain 計画の根。
    pub(crate) fn 根(&self) -> &計画の根 {
        &self.根
    }

    // @explain 根に属する形の描き方。
    pub(crate) fn 描き方list(&self) -> &[形の描き方] {
        &self.描き方list
    }
}
