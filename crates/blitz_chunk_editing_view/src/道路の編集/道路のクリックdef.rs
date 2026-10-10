//! 道路のクリック: 道作成のモードのクリックが、ダブルクリックの2回目かどうかの区別。クリックを何をするかへ決める工程は、結果の型(`道路を放したResult`)の関連関数が持つ。

use blitz_design::{MValueObject, M不変Data};

/// クリックの回数とは、道作成のモードのクリックが、短い間隔で同じ場所を続けて押した2回目(ダブルクリック)かどうかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum クリックの回数 {
    /// 1回目のクリック。
    一回目,
    /// ダブルクリックの2回目。
    二回目,
}

impl M不変Data for クリックの回数 {}
impl MValueObject for クリックの回数 {}
