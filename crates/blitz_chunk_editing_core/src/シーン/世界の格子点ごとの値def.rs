//! @explain @purpose @contract 世界の格子点ごとの値: 世界の格子の格子点ごとに1つの値を持つlistと、その区画割りの組。世界の高さの格子と世界の材質の格子が、範囲の切り出しと矩形のコピーと書き戻しをこの1つの型で共有する。
//! 値listの順は南の添字が外側、東の添字が内側であり、(0, 0) は世界の北西の角の格子点である。
//! 値を書き換える操作はどれも自分自身を値で受けて新しい値を返し、元の値を書き換えない。

use blitz_design::{MValueObject, M不変Data};

use super::格子点の矩形def::世界の格子点;
use crate::{チャンクの格子点の範囲, 世界の区画割り, 格子点の矩形};

/// @explain 世界の格子点ごとの値とは、世界の区画割りと、世界の格子点ごとの値を格子点の総数だけ並べたものの組のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 世界の格子点ごとの値<値> {
    区画割り: 世界の区画割り,
    値list: Vec<値>,
}

impl<値: Clone> M不変Data for 世界の格子点ごとの値<値> {}
impl<値: Clone + PartialEq> MValueObject for 世界の格子点ごとの値<値> {}

impl<値: Copy> 世界の格子点ごとの値<値> {
    // @explain どの格子点も同じ値を持つ格子を作る。
    pub(crate) fn 同じ値で作る(区画割り: 世界の区画割り, 値: 値) -> Self {
        Self {
            区画割り,
            値list: vec![値; 区画割り.世界の格子点の総数()],
        }
    }

    // @explain @purpose 値listの長さが格子点の総数と合えば作る。合わなければ、呼び出し側が自分の失敗へ写せるよう値listの長さを返す。
    pub(crate) fn try_from値list(区画割り: 世界の区画割り, 値list: Vec<値>) -> Result<Self, usize> {
        if 値list.len() != 区画割り.世界の格子点の総数() {
            return Err(値list.len());
        }
        Ok(Self { 区画割り, 値list })
    }

    pub(crate) fn 区画割り(&self) -> 世界の区画割り {
        self.区画割り
    }

    pub(crate) fn 値list(&self) -> &[値] {
        &self.値list
    }

    // @explain 格子点1つの値。
    pub(crate) fn 格子点の値(&self, 格子点: 世界の格子点) -> 値 {
        self.値list[値listの添字(self.区画割り, 格子点)]
    }

    // @explain 矩形の格子点の値を、南の添字を外側、東の添字を内側にしてコピーする。
    pub(crate) fn 矩形の値を切り出す(&self, 矩形: &格子点の矩形) -> Vec<値> {
        矩形.iter格子点().map(|格子点| self.格子点の値(格子点)).collect()
    }

    // @explain @purpose @contract 範囲が見る格子点の値を切り出す。高さ場と地表材質の重みを作るための値listになる。
    // 前提: 範囲はこの格子と同じ区画割りの範囲である。違えば添字が別の格子点を指すため、到達したらバグである。
    pub(crate) fn 範囲の値を切り出す(&self, 範囲: &チャンクの格子点の範囲) -> Vec<値> {
        self.範囲の値をlistへ切り出す(範囲, Vec::new())
    }

    // @explain @purpose 範囲が見る格子点の値を、渡された値listの確保を使い回して切り出す。値listの元の中身は捨てる。前提は `範囲の値を切り出す` と同じである。
    pub(crate) fn 範囲の値をlistへ切り出す(&self, 範囲: &チャンクの格子点の範囲, mut 値list: Vec<値>) -> Vec<値> {
        if 範囲.区画割り() != self.区画割り {
            panic!("範囲の区画割りが世界の格子の区画割りと同じであるという前提が破られた");
        }
        値list.clear();
        値list.extend(格子点の矩形::範囲の矩形(範囲).iter格子点().map(|格子点| self.格子点の値(格子点)));
        値list
    }

    // @explain @purpose @contract 範囲を焼きの重なり幅だけ外へ広げた正方形の値を、南の添字を外側、東の添字を内側にして順に読む。重なりは隣のチャンクの格子点の値であり、世界の外へはみ出す点は、最も近い世界の端の格子点の値を読む。
    // Vecを作らずに1つずつ返すのは、ブラシを押しているあいだ描画のたびに読むため、読み手が使い回す値listへ直に入れられるようにするためである。
    // 前提: 範囲はこの格子と同じ区画割りの範囲である。
    pub(crate) fn iter重なりまで広げた範囲の値(&self, 範囲: &チャンクの格子点の範囲) -> impl Iterator<Item = 値> + '_ {
        if 範囲.区画割り() != self.区画割り {
            panic!("範囲の区画割りが世界の格子の区画割りと同じであるという前提が破られた");
        }
        let 重なり幅 = usize::from(チャンクの格子点の範囲::焼きの重なり幅);
        let 広げた辺 = usize::from(self.区画割り.チャンクあたりの格子解像度().升目の数()) + 1 + 2 * 重なり幅;
        let 最後 = self.区画割り.世界の一辺の格子点の数() - 1;
        let 世界の添字 = move |北西の添字: usize, 広げた添字: usize| (北西の添字 + 広げた添字).saturating_sub(重なり幅).min(最後);
        let (北, 西, 一辺) = (範囲.北西の格子点の南の添字(), 範囲.北西の格子点の東の添字(), 最後 + 1);
        (0..広げた辺).flat_map(move |行| (0..広げた辺).map(move |列| self.値list[世界の添字(北, 行) * 一辺 + 世界の添字(西, 列)]))
    }

    // @explain 矩形の格子点へ、切り出した順の値を書き戻した値を返す。
    pub(crate) fn 矩形へ書き戻した値を返す(self, 矩形: &格子点の矩形, 戻す値: &[値]) -> Self {
        let mut 値list = self.値list;
        for (格子点, 値) in 矩形.iter格子点().zip(戻す値) {
            let 添字 = 値listの添字(self.区画割り, 格子点);
            値list[添字] = *値;
        }
        Self { 値list, ..self }
    }

    // @explain 矩形の格子点の値を、格子点と今の値から求めた値へ書き換えた値を返す。矩形の外は変えない。
    pub(crate) fn 矩形の値を書き換えた値を返す(self, 矩形: &格子点の矩形, mut 書き換え: impl FnMut(世界の格子点, 値) -> 値) -> Self {
        let mut 値list = self.値list;
        for 格子点 in 矩形.iter格子点() {
            let 添字 = 値listの添字(self.区画割り, 格子点);
            値list[添字] = 書き換え(格子点, 値list[添字]);
        }
        Self { 値list, ..self }
    }
}

// @explain 格子点の、値listの中の添字。
fn 値listの添字(区画割り: 世界の区画割り, 格子点: 世界の格子点) -> usize {
    格子点.南の添字() * 区画割り.世界の一辺の格子点の数() + 格子点.東の添字()
}
