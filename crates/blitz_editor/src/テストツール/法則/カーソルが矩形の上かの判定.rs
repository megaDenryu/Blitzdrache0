//! @purpose @contract カーソルが矩形の上かの判定の法則の回帰テスト。矩形は左上の角を含み、右の縁と下の縁を含まないことを守る。
#![allow(clippy::unwrap_used)]

use blitz_render::{シーンの描画寸法, シーンを描く矩形, 提示画像の中の物理画素の位置};
use winit::dpi::PhysicalPosition;

use crate::シーンビューdef::ウインドウの中のカーソルの位置;

struct カーソルの位置の見本 {
    名前: &'static str,
    位置: PhysicalPosition<f64>,
    矩形の上か: bool,
}

#[rustfmt::skip]
fn カーソルの位置の見本一覧() -> [カーソルの位置の見本; 5] {
    [
        カーソルの位置の見本 { 名前: "左上の角", 位置: PhysicalPosition::new(10.0, 20.0), 矩形の上か: true },
        カーソルの位置の見本 { 名前: "右下の角の手前", 位置: PhysicalPosition::new(39.9, 59.9), 矩形の上か: true },
        カーソルの位置の見本 { 名前: "右の縁の上", 位置: PhysicalPosition::new(40.0, 30.0), 矩形の上か: false },
        カーソルの位置の見本 { 名前: "下の縁の上", 位置: PhysicalPosition::new(15.0, 60.0), 矩形の上か: false },
        カーソルの位置の見本 { 名前: "左の縁の外", 位置: PhysicalPosition::new(9.9, 30.0), 矩形の上か: false },
    ]
}

#[test]
fn 矩形は左上の角を含み右の縁と下の縁を含まない() {
    let 原点 = 提示画像の中の物理画素の位置::左上の角().横の位置を置き換える(10).縦の位置を置き換える(20);
    let 矩形 = シーンを描く矩形::try_new(原点, シーンの描画寸法::new(30, 40)).unwrap();
    let mut 失敗一覧 = Vec::new();
    for 見本 in カーソルの位置の見本一覧() {
        let 実際 = ウインドウの中のカーソルの位置::from_winitの位置(見本.位置).unwrap().矩形の上か(矩形);
        if 実際 != 見本.矩形の上か {
            失敗一覧.push(format!("見本「{}」: 矩形の上かが {} のはずが {} になった", 見本.名前, 見本.矩形の上か, 実際));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
