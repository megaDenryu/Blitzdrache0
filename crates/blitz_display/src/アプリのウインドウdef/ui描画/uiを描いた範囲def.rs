//! UIを描いた範囲: メインのウインドウの1回のUIの実行が、提示画像の上に画素を描いた範囲を、UIが覆う物理画素の矩形のListとして持つ値。
//! 範囲は、egui がテッセレーションへ渡す前の図形のListから、形ごとに描く範囲を求めて決める(子の計算 `図形が描く範囲`)。テッセレーションの後のメッシュは、egui が同じ切り抜きの形を1つのメッシュへまとめるため、範囲を狭く決められない。
//! 論理座標の矩形から物理画素へは、egui が描く前に形を画素へ寄せて動いた辺の画素を含めて外向きに丸めて写す(`論理座標の矩形::calcウィンドウの中のuiが覆う矩形`)。UIの色が少しでも混じった画素を、範囲の外に残さないためである。
//! 範囲を計算するかは、アプリのウインドウを作るときの設定(子の値 `UIを描いた範囲の計算の有無`)で決まり、計算した範囲はその回のUIの描画成果に載る。使い道は、提示画像を読み戻して画素を確かめる側が、残しておく3Dの絵が持たない画素(UI)を除くことである。

#[path = "uiを描いた範囲def/uiが覆う物理画素の矩形def.rs"]
mod uiが覆う物理画素の矩形def;
#[cfg(test)]
#[path = "uiを描いた範囲def/uiを描いた範囲tests.rs"]
mod uiを描いた範囲tests;
#[path = "uiを描いた範囲def/uiを描いた範囲の計算の有無def.rs"]
mod uiを描いた範囲の計算の有無def;
#[path = "uiを描いた範囲def/図形が描く範囲.rs"]
mod 図形が描く範囲;

pub use uiが覆う物理画素の矩形def::UIが覆う物理画素の矩形;
pub use uiを描いた範囲の計算の有無def::UIを描いた範囲の計算の有無;

use blitz_design::{MValueObject, M不変Data};
use blitz_render::{ウィンドウ寸法, 提示画像の中の物理画素の位置};

use super::{点あたり画素数, 論理座標の矩形};

/// UIを描いた範囲とは、1回のUIの実行が提示画像の上に画素を描いた範囲を覆う、UIが覆う物理画素の矩形のListのことである。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UIを描いた範囲 {
    矩形list: Vec<UIが覆う物理画素の矩形>,
}

impl M不変Data for UIを描いた範囲 {}
impl MValueObject for UIを描いた範囲 {}

impl UIを描いた範囲 {
    /// UIが覆う物理画素の矩形のListから作る。
    pub fn from_uiが覆う物理画素の矩形list(矩形list: impl IntoIterator<Item = UIが覆う物理画素の矩形>) -> Self {
        Self { 矩形list: 矩形list.into_iter().collect() }
    }

    /// 形が描く論理座標の矩形のListを、UIの実行の点あたり画素数で外向きに物理画素へ丸め、ウィンドウの内側へ切り詰めて作る。面積が0になった矩形は描く画素を持たないため除く。
    pub(super) fn from論理座標の矩形list(矩形list: &[論理座標の矩形], 倍率: 点あたり画素数, ウィンドウ: ウィンドウ寸法) -> Self {
        Self::from_uiが覆う物理画素の矩形list(矩形list.iter().filter_map(|矩形| 矩形.calcウィンドウの中のuiが覆う矩形(倍率, ウィンドウ)))
    }

    /// 提示画像の中の位置の画素が、範囲のどれかの矩形に入るか。
    pub fn 含むか(&self, 位置: 提示画像の中の物理画素の位置) -> bool {
        self.矩形list.iter().any(|矩形| 矩形.含むか(位置))
    }
}
