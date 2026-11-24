//! uvの重なりの除き方: 同じ UV の位置に重なる点と、同じ2つの UV の位置を結ぶ線分を、1回だけ取り出す計算。受け取るのは UV の位置か線分の列と、取り出す前の数の見込みであり、返すのは最初に現れたものだけを並べた列である(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5)。
//! 平面図は、面ごとに線と点を描くので、隣り合う面が共有する辺は同じ位置の線が2本、同じ頂点で同じ UV の位置に置いた面の角は同じ位置の点が面の数だけ重なる。重なっていた半透明の線と点は1回だけ描かれ、共有する辺の線と、多くの面が集まる点は、重ねて描いたときより少し薄く見える。欄へ渡す図形の数と描く費用は減る。
//! 位置の比べ方は、`UVの位置` の `Eq` である。2つの成分が等しい位置は同じ位置として扱う(`0.0` と `-0.0` は同じ位置である)。

use std::collections::HashSet;

use blitz_model_editing_core::UVの位置;

use super::uvの線分def::UVの線分;

/// 同じ UV の位置を、最初に現れた1回だけ取り出す。元の並びの順を保つ。見込みの数は、見た位置の集合の初めの容量である。
pub(crate) fn iter重なりを除いた位置(位置iter: impl Iterator<Item = UVの位置>, 見込みの数: usize) -> impl Iterator<Item = UVの位置> {
    let mut 見た位置set = HashSet::with_capacity(見込みの数);
    位置iter.filter(move |位置| 見た位置set.insert(*位置))
}

/// 同じ2つの UV の位置を結ぶ線分を、向きによらず、最初に現れた1回だけ取り出す。元の並びの順を保つ。見込みの数は、見た線分の集合の初めの容量である。
pub(crate) fn iter重なりを除いた線分(線分iter: impl Iterator<Item = UVの線分>, 見込みの数: usize) -> impl Iterator<Item = UVの線分> {
    let mut 見た線分set = HashSet::with_capacity(見込みの数);
    線分iter.filter(move |線分| 見た線分set.insert(線分.to向きを揃えた線分()))
}
