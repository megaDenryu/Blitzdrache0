//! 共有される面の角の識別子Set: UV のパネルの選んだ面の角と動かす面の角の識別子の集合を、複製せず `Arc` で共有して読むために包む値。
//! 欄の出来事(ポインタが動くたびを含む)ごとにパネルの値を作り直すため、集合は1つの実体を `Arc` で共有する。`M不変Data` の型は `Arc` の中身を持てないため、共有する側はこの値で包む(設計オントロジー 2.5.3 の共通の法則3)。

use std::collections::BTreeSet;

use blitz_design::M共有される不変Data;
use blitz_model_editing_core::面の角の識別子;

/// 共有される面の角の識別子Setとは、UV のパネルで選択した、または動かす対象の面の角の識別子の集合を、`Arc` で共有して読む1つの実体として包んだもののことである。
#[derive(Debug, PartialEq, Default)]
pub(crate) struct 共有される面の角の識別子Set {
    面の角set: BTreeSet<面の角の識別子>,
}

impl M共有される不変Data for 共有される面の角の識別子Set {}

impl 共有される面の角の識別子Set {
    /// 面の角の識別子の集合を包む。
    pub(crate) fn new(面の角set: BTreeSet<面の角の識別子>) -> Self {
        Self { 面の角set }
    }

    /// 包んだ面の角の識別子の集合。
    pub(crate) fn 面の角set(&self) -> &BTreeSet<面の角の識別子> {
        &self.面の角set
    }
}
