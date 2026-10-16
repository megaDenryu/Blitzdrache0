//! 要素が1つなら確保しない並び。要素が1つのあいだは値を直に持ち、2つ目を足したときに初めてヒープの並びを確保する、順に並べた集まりである。
//!
//! 1フレームの描画は、ウインドウごと・視点ごとの並びを毎フレーム作る。ゲームはウインドウ1つ・視点1つで描くため、これらの並びを`Vec`で持つと、要素1つのためにヒープの確保と解放を毎フレーム払う。
//! この型は、借用を持つため持ち主の型が作業用の並びとして持ち続けられない並びと、そのフレームの外へ渡す並び(報告の視点ごとの値など)に使う。読む側は`Deref`でスライスとして読む。
//! 参照: `_doc/設計/映し方と描き方の実装の設計.md`「4.7 ゲームの視点がエディターだけの処理の費用を払わない形(性能の要求2)」

use std::ops::{Deref, DerefMut};

/// 要素が1つなら確保しない並びとは、要素が無いか、1つの要素を直に持つか、2つ以上の要素をヒープの並びで持つかの区別のことである。並びの順は足した順である。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 要素が1つなら確保しないList<T> {
    空,
    一つ(T),
    複数(Vec<T>), // 2つ以上の要素を持つ
}

impl<T> Default for 要素が1つなら確保しないList<T> {
    fn default() -> Self {
        Self::空
    }
}

impl<T> 要素が1つなら確保しないList<T> {
    /// 末尾へ1つの要素を足す。2つ目を足したときだけ、ヒープの並びを確保して1つ目と並べる。
    pub(crate) fn 末尾へ足す(&mut self, 要素: T) {
        *self = match std::mem::take(self) {
            Self::空 => Self::一つ(要素),
            Self::一つ(先頭) => Self::複数(vec![先頭, 要素]),
            Self::複数(mut 並び) => {
                並び.push(要素);
                Self::複数(並び)
            }
        };
    }
}

impl<T> Deref for 要素が1つなら確保しないList<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        match self {
            Self::空 => &[],
            Self::一つ(要素) => std::slice::from_ref(要素),
            Self::複数(並び) => 並び,
        }
    }
}

impl<T> DerefMut for 要素が1つなら確保しないList<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        match self {
            Self::空 => &mut [],
            Self::一つ(要素) => std::slice::from_mut(要素),
            Self::複数(並び) => 並び,
        }
    }
}

impl<T> IntoIterator for 要素が1つなら確保しないList<T> {
    type Item = T;
    type IntoIter = std::iter::Chain<std::option::IntoIter<T>, std::vec::IntoIter<T>>;

    /// 足した順に要素を取り出す。要素が1つまでの並びは、空のヒープの並びを確保せずに連ねる。
    fn into_iter(self) -> Self::IntoIter {
        match self {
            Self::空 => None.into_iter().chain(Vec::new()),
            Self::一つ(要素) => Some(要素).into_iter().chain(Vec::new()),
            Self::複数(並び) => None.into_iter().chain(並び),
        }
    }
}

impl<T> FromIterator<T> for 要素が1つなら確保しないList<T> {
    fn from_iter<I: IntoIterator<Item = T>>(要素の並び: I) -> Self {
        let mut 並び = Self::default();
        for 要素 in 要素の並び {
            並び.末尾へ足す(要素);
        }
        並び
    }
}

#[cfg(test)]
#[path = "要素が1つなら確保しないlistdef/要素が1つなら確保しないlisttests.rs"]
mod 要素が1つなら確保しないlisttests;
