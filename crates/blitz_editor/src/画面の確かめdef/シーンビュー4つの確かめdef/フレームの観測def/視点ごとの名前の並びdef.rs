//! 視点ごとの名前の並びと描き方ごとの描画資源の数: シーンビュー4つのフレームの観測が、レンダラーの視点ごとに区切ったパスの名前と、描き方ごとの視点ごとの描画資源の数を、エディターの中で組める値へ写して持つ型。
//!
//! レンダラーの値をそのまま持たないのは、レンダラーの値はレンダラーの中でしか組めず、GPU を使わない試験が判定を確かめられないためである。
//! 置き場とは、パスの名前を積んだ場所のことであり、全視点で共有する前段を0番、描いた順の視点を1番から数える。1フレームに1回のパスがどの置き場に積まれたかを数えるために使う。

use blitz_design::{MValueObject, M不変Data, M観測結果};

/// 描いた視点の名前とは、1つの視点が積んだパスの名前を積んだ順に並べた値と、その視点を置いた描画入力の中の位置の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 描いた視点の名前 {
    置いた順の位置: usize,
    名前: Vec<&'static str>,
}

impl M不変Data for 描いた視点の名前 {}
impl MValueObject for 描いた視点の名前 {}

impl 描いた視点の名前 {
    pub(crate) fn new(置いた順の位置: usize, 名前: Vec<&'static str>) -> Self {
        Self { 置いた順の位置, 名前 }
    }

    pub(crate) fn 置いた順の位置(&self) -> usize {
        self.置いた順の位置
    }

    pub(crate) fn 名前(&self) -> &[&'static str] {
        &self.名前
    }
}

/// 視点ごとの名前の並びとは、1フレームのパスの名前を、全視点で共有する前段の名前の並びと、描いた順の視点ごとの名前の並びに区切った値のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 視点ごとの名前の並び {
    共有の前段: Vec<&'static str>,
    描いた順: Vec<描いた視点の名前>,
}

impl M不変Data for 視点ごとの名前の並び {}
impl M観測結果 for 視点ごとの名前の並び {}

impl 視点ごとの名前の並び {
    pub(crate) fn new(共有の前段: Vec<&'static str>, 描いた順: Vec<描いた視点の名前>) -> Self {
        Self { 共有の前段, 描いた順 }
    }

    /// 描いた順の視点ごとの名前の並び。
    pub(crate) fn 描いた順(&self) -> &[描いた視点の名前] {
        &self.描いた順
    }

    /// 置き場ごとの名前の並び。共有の前段を0番に置き、描いた順の視点を1番から続ける。
    pub(crate) fn 置き場ごとの名前(&self) -> Vec<&[&'static str]> {
        std::iter::once(self.共有の前段.as_slice()).chain(self.描いた順.iter().map(描いた視点の名前::名前)).collect()
    }
}

/// 描き方ごとの描画資源の数とは、レンダラーが今持っている視点ごとの描画資源を、完全な描き方と簡単な描き方に分けて数えた数の組のことである。判定は、開いているシーンビューを描き方ごとに数えた同じ型の値と比べる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct 描き方ごとの描画資源の数 {
    完全な描き方: usize,
    簡単な描き方: usize,
}

impl M不変Data for 描き方ごとの描画資源の数 {}
impl M観測結果 for 描き方ごとの描画資源の数 {}

impl 描き方ごとの描画資源の数 {
    /// 完全な描き方の数を置き換えた値。
    pub(crate) fn with完全な描き方(self, 完全な描き方: usize) -> Self {
        Self { 完全な描き方, ..self }
    }

    /// 簡単な描き方の数を置き換えた値。
    pub(crate) fn with簡単な描き方(self, 簡単な描き方: usize) -> Self {
        Self { 簡単な描き方, ..self }
    }
}
