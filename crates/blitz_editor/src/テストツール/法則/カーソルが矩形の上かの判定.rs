//! カーソルが矩形の上かの判定の法則の回帰テスト。矩形は左上の角を含み、右の縁と下の縁を含まないことを守る。
#![allow(clippy::unwrap_used)]

use blitz_render::{シーンの描画寸法, シーンを描く矩形, 提示画像の中の物理画素の位置};
use winit::dpi::PhysicalPosition;

use crate::シーンビューdef::ウィンドウの中のカーソルの位置;

fn 位置(winitの位置: PhysicalPosition<f64>) -> ウィンドウの中のカーソルの位置 {
    ウィンドウの中のカーソルの位置::from_winitの位置(winitの位置).unwrap()
}

#[test]
fn 矩形は左上の角を含み右下の角を含まない() {
    let 原点 = 提示画像の中の物理画素の位置::左上の角().横の位置を置き換える(10).縦の位置を置き換える(20);
    let 矩形 = シーンを描く矩形::try_new(原点, シーンの描画寸法::new(30, 40)).unwrap();
    assert!(位置(PhysicalPosition::new(10.0, 20.0)).矩形の上か(矩形));
    assert!(位置(PhysicalPosition::new(39.9, 59.9)).矩形の上か(矩形));
    assert!(!位置(PhysicalPosition::new(40.0, 30.0)).矩形の上か(矩形));
    assert!(!位置(PhysicalPosition::new(15.0, 60.0)).矩形の上か(矩形));
    assert!(!位置(PhysicalPosition::new(9.9, 30.0)).矩形の上か(矩形));
}
