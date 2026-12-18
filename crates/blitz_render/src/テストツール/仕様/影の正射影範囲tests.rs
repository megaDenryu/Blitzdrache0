//! @see 参照: `_doc/設計/エンジンのAPI/blitz_renderのAPI.md`「6. 光・影の多段・点光源の影」

#![allow(clippy::unwrap_used)]

use crate::{ライティング入力Error, 影正射影範囲};
use blitz_math::メートル;

struct 影の範囲の見本 {
    名前: &'static str,
    半幅: f32,
    近: f32,
    遠: f32,
}

#[rustfmt::skip]
fn 影の範囲の見本一覧() -> [影の範囲の見本; 2] {
    [
        影の範囲の見本 { 名前: "近遠が逆", 半幅: 4.0, 近: 20.0, 遠: 0.1 },
        影の範囲の見本 { 名前: "半幅が零", 半幅: 0.0, 近: 0.1, 遠: 20.0 },
    ]
}

#[test]
fn 影の正射影範囲は近遠の逆転と非正の半幅を拒む() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in 影の範囲の見本一覧() {
        if !matches!(
            影正射影範囲::try_new(メートル::new(見本.半幅), メートル::new(4.0), メートル::new(見本.近), メートル::new(見本.遠)),
            Err(ライティング入力Error::影正射影範囲不正)
        ) {
            失敗一覧.push(format!("見本「{}」: 結果が期待と違う", 見本.名前));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
