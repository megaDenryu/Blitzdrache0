//! @explain @purpose そのフレームに描くウインドウの3つの段階の値と、描くウインドウが持つ描く視点。番号を確認した予定・描画を始めて視点の矩形を確定したウインドウ・提示画像を取得できたウインドウであり、3Dの描画の工程はこの順に値を移していく。
//! 段階ごとに型を分けるのは、矩形を確定していないウインドウを命令を積む工程へ渡す呼び出しや、画像を取得していないウインドウを提示へ渡す呼び出しを、型の上で書けなくするためである。
//! 取得できたウインドウの描く視点を描く順に返す`iter描く視点`もここが持つ。視点の材料と命令を積む材料は、どちらもこの順に並ぶ。描き方の資源を読む使い手は、入力と位置を`描く視点の照合`で組にしてから読む。
//! 描く視点は、そのフレームで3Dを描き直すか残しておいた3Dの絵を複写するかを持つ(`この描画での3dの絵def`)。複写する視点も描く視点の列に入れるのは、提示画像の中で描く順と、報告の列の順を入力の順のまま保つためである。

#[path = "描くウインドウdef/この描画での3dの絵def.rs"]
pub(in crate::renderer) mod この描画での3dの絵def;
#[path = "描くウインドウdef/描く視点の照合def.rs"]
mod 描く視点の照合def;

pub(in crate::renderer) use 描く視点の照合def::描く視点の照合;

use super::super::presentation::取得済み提示;
use super::super::ウインドウの描画先の表def::ウインドウの描画先の場所;
use super::super::視点ごとの描画資源の表def::描き方ごとの確認済み位置;
use super::super::視点ごとの描画資源格納先def::中間画像を合わせた矩形;
use crate::extent::提示の寸法;
use crate::フレーム描画入力def::{フレーム描画入力, 型を消した視点ごとの入力};

/// @explain @contract 番号を確認した、描く予定の1つのウインドウ。`入力の順番`はフレーム描画入力のウインドウの順番であり、0がメインのウインドウである。
pub(in crate::renderer) struct 描くウインドウの予定 {
    pub(in crate::renderer) 在りか: ウインドウの描画先の場所,
    pub(in crate::renderer) 入力の順番: usize,
    pub(in crate::renderer) 視点の位置一覧: Vec<描き方ごとの確認済み位置>,
}

/// @explain @contract そのフレームに描く1つの視点。表の位置と、中間画像を寸法へ合わせ終えた矩形と、3Dを描き直すか残しておいた絵を複写するかを持つ。列の順は入力の視点ごとの入力の順である。
pub(in crate::renderer) struct 描く視点 {
    pub(in crate::renderer) 位置: 描き方ごとの確認済み位置,
    pub(in crate::renderer) 矩形: 中間画像を合わせた矩形,
    pub(in crate::renderer) 扱い: この描画での3dの絵def::この描画での3Dの絵,
}

/// @explain 描画を始め、視点の矩形を確定した1つのウインドウ。
pub(in crate::renderer) struct 描くウインドウ {
    pub(in crate::renderer) 在りか: ウインドウの描画先の場所,
    pub(in crate::renderer) 入力の順番: usize,
    pub(in crate::renderer) 描く視点一覧: Vec<描く視点>,
}

impl 描くウインドウ {
    /// @explain @contract このウインドウの先頭の視点が、入力の全ウインドウの視点ごとの入力をウインドウの順番の順に並べた中で何番目か。前のウインドウの視点の数の和である。
    /// フレームの描画の報告の視点ごとの列は、この位置から数える。
    pub(in crate::renderer) fn calc先頭の視点の位置(&self, 入力: &フレーム描画入力<'_>) -> usize {
        calc前のウインドウの視点の数(入力, self.入力の順番)
    }
}

// @explain @purpose ウインドウの順番が`順番`より前のウインドウの視点の数の和。報告の列の位置はレンダラーが決める数え方であり、入力の型は持たない。
// 毎フレームの列を確保せずに数えるため、ウインドウの視点listの長さをその場で足す。
fn calc前のウインドウの視点の数(入力: &フレーム描画入力<'_>, 順番: usize) -> usize {
    (0..順番).map(|前の順番| 入力.ウインドウの視点list(前の順番).len()).sum()
}

/// @explain @contract 提示画像を取得できた1つのウインドウ。提示の寸法は、取得したときのそのウインドウの描画先の寸法であり、命令を積む工程と読み戻しはこの寸法を読む。
pub(in crate::renderer) struct 取得したウインドウ {
    pub(in crate::renderer) ウインドウ: 描くウインドウ,
    pub(in crate::renderer) 取得済み: 取得済み提示,
    pub(in crate::renderer) 提示の寸法: 提示の寸法,
}

/// @explain 取得できたウインドウの順に、ウインドウごとの描く順で、描き方と映し方の型引数を消した視点の入力と描く視点の組を返す。使い手は描き方と映し方を入力の選択肢で照合する。
pub(in crate::renderer) fn iter描く視点<'b, 'a>(
    入力: &'b フレーム描画入力<'a>, 取得したウインドウlist: &'b [取得したウインドウ]
) -> impl Iterator<Item = (&'b 型を消した視点ごとの入力<'a>, &'b 描く視点)> {
    取得したウインドウlist.iter().flat_map(move |取得| 入力.ウインドウの視点list(取得.ウインドウ.入力の順番).iter().zip(&取得.ウインドウ.描く視点一覧))
}
