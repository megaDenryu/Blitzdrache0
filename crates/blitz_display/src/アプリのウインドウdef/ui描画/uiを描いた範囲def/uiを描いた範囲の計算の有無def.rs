//! UIを描いた範囲の計算の有無: アプリのウインドウを作るときに決める、UIを実行するたびにUIを描いた範囲を計算するかの設定。
//! 範囲を読むのは、提示画像を読み戻して3Dの絵の画素を確かめる起動だけである。ほかの起動(ゲームと人が使うエディター)で、描画ごとに形の数に比例する走査とListの確保をしないため、呼び出し側が毎描画に渡す値でなく、作るときの設定にする。

use blitz_design::{MValueObject, M不変Data};
use egui::epaint::ClippedShape;

use super::super::論理座標の矩形;
use super::図形が描く範囲::calc図形が描く論理座標の矩形;

/// UIを描いた範囲の計算の有無とは、UIの実行ごとにメインのウインドウにUIを描いた範囲を計算するか、しないかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UIを描いた範囲の計算の有無 {
    /// 計算し、UIの描画出力に載せる。
    計算する,
    /// 計算しない。UIの描画出力は範囲を持たない。
    計算しない,
}

impl M不変Data for UIを描いた範囲の計算の有無 {}
impl MValueObject for UIを描いた範囲の計算の有無 {}

impl UIを描いた範囲の計算の有無 {
    /// 計算する設定なら、テッセレーションへ渡す前の図形のListが画素を描く論理座標の矩形のListを計算する。計算しない設定なら `None` を返す。
    pub(in super::super) fn calc図形が描く範囲(self, 図形: &[ClippedShape]) -> Option<Vec<論理座標の矩形>> {
        match self {
            Self::計算する => Some(calc図形が描く論理座標の矩形(図形)),
            Self::計算しない => None,
        }
    }
}
