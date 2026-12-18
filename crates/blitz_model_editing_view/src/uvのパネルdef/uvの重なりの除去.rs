//! @explain @purpose @see uvの重なりの除去: 同じ UV の位置に重なる点と、同じ2つの UV の位置を結ぶ線分を、1回だけ取り出す計算。受け取るのは UV の位置か線分の列と、重複判定用集合の初期容量であり、返すのは最初に現れたものだけを順に並べた列である(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5)。
//! 平面図は、面ごとに線と点を描くので、隣り合う面が共有する辺は同じ位置の線が2本、同じ頂点で同じ UV の位置に置いた面の角は同じ位置の点が面の数だけ重なる。重なっていた半透明の線と点は1回だけ描かれ、共有する辺の線と、多くの面が集まる点は、重ねて描いたときより少し薄く見える。欄へ渡す図形の数と描く計算コストは減る。
//! 位置の比べ方は、`UVの位置` の `Eq` である。2つの成分が等しい位置は同じ位置として扱う(`0.0` と `-0.0` は同じ位置である)。
//! 出現済みの位置と線分の集合には、既定の SipHash でなく `UVの位置のハッシュ器` を使う。UV のパネルで面の角をドラッグするあいだ、描画1回ごとに面の角の数の2倍ほど入れるためである。

use std::collections::HashSet;

use blitz_model_editing_core::UVの位置;

use super::uvの位置のハッシュ器def::UVの位置のハッシュ器;
use super::uvの線分def::UVの線分;

/// @explain 同じ UV の位置を、最初に現れた1回だけ取り出す。元の順を保つ。初期容量は、重複判定用の集合に最初に確保する容量である。
pub(crate) fn iter重なりを除いた位置(位置の反復子: impl Iterator<Item = UVの位置>, 初期容量: usize) -> impl Iterator<Item = UVの位置> {
    let mut 出現済みの位置set = HashSet::with_capacity_and_hasher(初期容量, UVの位置のハッシュ器::default());
    位置の反復子.filter(move |位置| 出現済みの位置set.insert(*位置))
}

/// @explain 同じ2つの UV の位置を結ぶ線分を、向きによらず、最初に現れた1回だけ取り出す。元の順を保つ。初期容量は、重複判定用の集合に最初に確保する容量である。
pub(crate) fn iter重なりを除いた線分(線分の反復子: impl Iterator<Item = UVの線分>, 初期容量: usize) -> impl Iterator<Item = UVの線分> {
    let mut 出現済みの線分set = HashSet::with_capacity_and_hasher(初期容量, UVの位置のハッシュ器::default());
    線分の反復子.filter(move |線分| 出現済みの線分set.insert(線分.calc向きを揃えた線分()))
}
