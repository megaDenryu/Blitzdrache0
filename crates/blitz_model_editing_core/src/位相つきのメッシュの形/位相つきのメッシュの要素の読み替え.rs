//! @explain @purpose 位相つきのメッシュの要素の読み替え: メッシュの中の番号と要素を行き来する計算(頂点の識別子へ読み替える)と、頂点数・属性の領域ごとの要素数・由来の深さの最大値を算出する計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): どの計算も、入力(面・辺・領域)から答え(頂点の識別子・数)を返すだけで、メッシュの状態を書き換えず、メッシュが公開している参照用のメソッドだけを使う。

use blitz_design::MEntity;

use super::{メッシュの辺, メッシュの面, 位相つきのメッシュ};
use crate::{属性の領域, 要素の領域, 辺の両端, 頂点の識別子};

impl 位相つきのメッシュ {
    /// @explain @contract 面の角を、頂点の識別子の列へ変換する。順序は面の角と同じ向きである。前提: 面がこのメッシュに属する面である。
    pub fn 面の角の頂点の識別子list(&self, 面: &メッシュの面) -> Vec<頂点の識別子> {
        面.角list().iter().map(|番号| self.頂点list().頂点(*番号).識別子().clone()).collect()
    }

    /// @explain @contract 辺を、両端の頂点の識別子の組へ変換する。前提: 辺がこのメッシュに属する辺である。
    pub fn 辺の両端(&self, 辺: &メッシュの辺) -> 辺の両端 {
        let 一方 = self.頂点list().頂点(辺.小さい方の端()).識別子().clone();
        let 他方 = self.頂点list().頂点(辺.大きい方の端()).識別子().clone();
        match 辺の両端::try_from両端の頂点(一方, 他方) {
            Ok(両端) => 両端,
            Err(理由) => panic!("メッシュの辺は異なる2つの頂点を結ぶ不変条件が破れている: {理由}"),
        }
    }

    // @explain @purpose 頂点数。上限(100万)と比べる計算に使うので、u64 で返す。
    pub(crate) fn calc頂点数(&self) -> u64 {
        u64::try_from(self.頂点list().len()).unwrap_or(u64::MAX)
    }

    // @explain @purpose 頂点の識別子と面の識別子の、由来の深さの最大値。要素が無ければ0である。操作を適用する前に、由来の深さの上限と比べるために使う。
    pub(crate) fn calc由来の深さの最大値(&self) -> u32 {
        let 頂点の深さ = self.頂点list().iter().map(|頂点| 頂点.識別子().由来の深さ());
        let 面の深さ = self.面list().iter().map(|面| 面.識別子().由来の深さ());
        頂点の深さ.chain(面の深さ).max().unwrap_or(0)
    }

    // @explain 領域の要素の数。面の角の領域では、面の角の数である。
    pub(crate) fn calc要素の数(&self, 領域: impl Into<属性の領域>) -> usize {
        match 領域.into() {
            属性の領域::要素(要素の領域::頂点) => self.頂点list().len(),
            属性の領域::要素(要素の領域::辺) => self.辺list().len(),
            属性の領域::要素(要素の領域::面) => self.面list().len(),
            属性の領域::面の角 => self.面の角list().calc面の角の数(),
        }
    }

    // @explain 頂点と辺と面の要素の数の合計。面の角は要素でなく、数えない。
    pub(crate) fn calc全要素の数(&self) -> usize {
        要素の領域::全部.iter().fold(0_usize, |合計, 領域| 合計.saturating_add(self.calc要素の数(*領域)))
    }
}
