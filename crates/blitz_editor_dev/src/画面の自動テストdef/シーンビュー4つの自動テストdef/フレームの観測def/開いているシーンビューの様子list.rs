//! @explain @purpose 開いているシーンビューの様子List: シーンビュー4つのフレームの観測結果が、開いているシーンビューごとの様子を番号の順に並べて持ち、List全体への問い合わせ(置いた順の位置や番号でのシーンビューの引き当て・置いた順にした並べ替え・見本の数のシーンビューがどれも描き直したか・描き方ごとの数)を持つ部分構造。
//! 提示画像と描画資源の数の判定は、どれもこのListからシーンビューの様子を検索するため、このListを借りて読む。

use blitz_design::{M不変Data, M観測結果};
use blitz_editor_view::{シーンビューの番号, 並べ方の見本};
use blitz_render::描き方Kind;

use super::描き方ごとの描画資源の数def::描き方ごとの描画資源の数の観測結果;
use super::置いた順の位置def::置いた順の位置;
use super::開いているシーンビューの様子def::開いているシーンビューの様子;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 開いているシーンビューの様子List {
    様子: Vec<開いているシーンビューの様子>,
}

impl M不変Data for 開いているシーンビューの様子List {}
impl M観測結果 for 開いているシーンビューの様子List {}

impl 開いているシーンビューの様子List {
    pub(crate) fn new(様子: Vec<開いているシーンビューの様子>) -> Self {
        Self { 様子 }
    }

    pub(crate) fn 様子(&self) -> &[開いているシーンビューの様子] {
        &self.様子
    }

    /// @explain 置いた順の位置に置いたシーンビューの様子。置いていなければ無い。
    pub(crate) fn 置いた順の位置のシーンビュー(&self, 位置: 置いた順の位置) -> Option<&開いているシーンビューの様子> {
        self.様子.iter().find(|様子| 様子.置いた().is_some_and(|置いた| 置いた.置いた順の位置() == 位置))
    }

    pub(crate) fn to置いたシーンビューを置いた順list(&self) -> Vec<開いているシーンビューの様子> {
        let mut 位置と様子: Vec<(置いた順の位置, 開いているシーンビューの様子)> = self.様子.iter().filter_map(|様子| 様子.置いた().map(|置いた| (置いた.置いた順の位置(), *様子))).collect();
        位置と様子.sort_by_key(|(位置, _)| *位置);
        位置と様子.into_iter().map(|(_, 様子)| 様子).collect()
    }

    /// @explain 番号のシーンビューの様子。開いていなければ無い。
    pub(crate) fn 番号のシーンビュー(&self, 番号: シーンビューの番号) -> Option<&開いているシーンビューの様子> {
        self.様子.iter().find(|様子| 様子.番号() == 番号)
    }

    /// @explain @contract 見本「シーンビュー4つ」が開く数のシーンビューが開き、どれも描画入力に置かれて3Dを描き直し、描き方が条件を満たすか。
    pub(crate) fn 見本の数がどれも描き直したか(&self, 描き方の条件: impl Fn(描き方Kind) -> bool) -> bool {
        self.様子.len() == 並べ方の見本::シーンビュー4つ.置くシーンビューの数() && self.様子.iter().all(|様子| 様子.置いて描き直したか() && 描き方の条件(様子.描き方()))
    }

    /// @explain @purpose 開いているシーンビューを描き方ごとに数えた数。レンダラーの描き方ごとの描画資源の数と比べるために使う。
    pub(crate) fn calc描き方ごとの数(&self) -> 描き方ごとの描画資源の数の観測結果 {
        let 数える = |描き方| self.様子.iter().filter(|様子| 様子.描き方() == 描き方).count();
        描き方ごとの描画資源の数の観測結果::default().with完全な描き方(数える(描き方Kind::完全な描き方)).with簡単な描き方(数える(描き方Kind::簡単な描き方))
    }
}
