//! 操作開始時に覚えた値: シーンビュー4つの自動テストが、手順の操作を行う前に読んで覚え、後のフレームの判定へ引数で渡す値(レンダラーの諦めたフレームの数・見本を当てる前に操作中だったシーンビュー・ホイールを回す前の縦の長さ)。
//! 操作を行った後には読めない値だけを持つ。判定は観測を持つ値のメソッドとして `観測ごとの判定def` の1か所に置き、覚えた値はこの値で受け取る。
//! 参照: `_doc/設計/映し方と描き方の実装の設計.md`「4.6」の U5a2b の行

use blitz_design::{MValueObject, M不変Data};
use blitz_editor::起動の入口::パス別GPU時間の計測を諦めたフレーム数;
use blitz_editor_view::シーンビューの番号;

use super::ホイールの前の縦の長さdef::ホイールの前の縦の長さ;

/// 操作開始時に覚えた値とは、手順を始めた時点の諦めたフレームの数(読むまでは `None`)と、見本を当てる前に操作中だったシーンビュー(操作中のシーンビューが無ければ、または読むまでは `None`)と、ホイールを回す前の縦の長さ(回す前は `None`)の組のことである。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(in super::super) struct 操作開始時に覚えた値 {
    諦めたフレーム数: Option<パス別GPU時間の計測を諦めたフレーム数>,
    見本を当てる前の操作中シーンビュー: Option<シーンビューの番号>,
    ホイールの前の縦の長さ: Option<ホイールの前の縦の長さ>,
}

impl M不変Data for 操作開始時に覚えた値 {}
impl MValueObject for 操作開始時に覚えた値 {}

impl 操作開始時に覚えた値 {
    /// 手順を始めた時点の諦めたフレームの数を置き換えた値。
    pub(in super::super) fn with諦めたフレーム数(self, 数: パス別GPU時間の計測を諦めたフレーム数) -> Self {
        Self { 諦めたフレーム数: Some(数), ..self }
    }

    /// 見本を当てる前に操作中だったシーンビュー(無ければ `None`)を置き換えた値。
    pub(in super::super) fn with見本を当てる前の操作中シーンビュー(self, 操作中: Option<シーンビューの番号>) -> Self {
        Self {
            見本を当てる前の操作中シーンビュー: 操作中,
            ..self
        }
    }

    /// ホイールを回す前の縦の長さ(読めなければ `None`)を置き換えた値。
    pub(in super::super) fn withホイールの前の縦の長さ(self, ホイールの前の縦の長さ: Option<ホイールの前の縦の長さ>) -> Self {
        Self { ホイールの前の縦の長さ, ..self }
    }

    pub(in super::super) fn 諦めたフレーム数(&self) -> Option<パス別GPU時間の計測を諦めたフレーム数> {
        self.諦めたフレーム数
    }

    pub(in super::super) fn 見本を当てる前の操作中シーンビュー(&self) -> Option<シーンビューの番号> {
        self.見本を当てる前の操作中シーンビュー
    }

    pub(in super::super) fn ホイールの前の縦の長さ(&self) -> Option<ホイールの前の縦の長さ> {
        self.ホイールの前の縦の長さ
    }
}
