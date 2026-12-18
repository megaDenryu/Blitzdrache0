//! @proof @contract 頁に分ける節: 書き出しが頁に分ける前の、カタログの表の1つの節の全体。節の見出しと、節の全部の行を持ち、列はいつも全部の状態である。頁(`表の頁`)は、この節から区画を切り出して作る。
//! 区画を切り出すときは、区画が節の列と行の範囲内にあるかを検査し、外なら失敗にする。黙って短く切ると、区画の取り違えが、行や列の少ない頁として気づかれずに出るためである。
//! 切り出しの失敗の型は、この型の操作が返す値であり、この型と一緒に読むため同じファイルに置く。

use std::collections::VecDeque;

use blitz_design::{MValueObject, M不変Data};

use super::表の区画def::表の区画;
use crate::表の見せ方def::表の頁;
use crate::見本の行::{並べる行, 見本の状態};

/// @proof 頁に分ける節とは、書き出しが頁に分ける前の、カタログの表の1つの節の見出しと、その節の全部の行のことである。列は、いつも全部の状態の列である。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 頁に分ける節 {
    見出し: &'static str,
    行list: Vec<並べる行>, // 節の全部の行。表の行の順
}
impl M不変Data for 頁に分ける節 {}
impl MValueObject for 頁に分ける節 {}

impl 頁に分ける節 {
    /// @explain カタログの表の全部の節を、表の上から並べる順に作る。
    pub(super) fn 全部の節list() -> VecDeque<Self> {
        並べる行::節list()
            .iter()
            .map(|節| Self {
                見出し: 節.見出し(),
                行list: 節.行list().to_vec(),
            })
            .collect()
    }

    pub(super) const fn 見出し(&self) -> &'static str {
        self.見出し
    }

    pub(super) fn 行の数(&self) -> usize {
        self.行list.len()
    }

    /// @explain @contract 区画の状態の列と行を、この節から切り出した頁を返す。区画が節の列か行の外にあれば、失敗を返す。
    pub(super) fn try_区画を切り出す(&self, 区画: &表の区画) -> Result<表の頁, 区画の切り出しError> {
        match (見本の状態::全部.get(区画.列の範囲().clone()), self.行list.get(区画.行の範囲().clone())) {
            (Some(列list), Some(行list)) => Ok(表の頁::from節の見出しと列と行(self.見出し, 列list.to_vec(), 行list.to_vec())),
            (None, _) | (_, None) => Err(区画の切り出しError {
                節の見出し: self.見出し,
                区画: 区画.clone(),
                行の数: self.行list.len(),
            }),
        }
    }
}

/// @proof @contract 区画の切り出しErrorとは、頁に分ける節から区画を切り出そうとして、区画が節の列か行の外にあった理由のことである。区画の作り方の誤りであり、起きたら書き出しを止める。
#[derive(Debug, thiserror::Error)]
#[error("節 {節の見出し} の区画({区画:?})が、節の状態の列か行({行の数}行)の外にある(頁の分け方の誤り)")]
pub(crate) struct 区画の切り出しError {
    節の見出し: &'static str,
    区画: 表の区画,
    行の数: usize,
}
