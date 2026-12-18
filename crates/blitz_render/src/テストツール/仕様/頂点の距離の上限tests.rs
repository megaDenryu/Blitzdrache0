//! @see 参照: `_doc/設計/エンジンのAPI/blitz_renderのAPI.md`「3. 頂点と地表の重みを替える」

#![allow(clippy::unwrap_used)]

use crate::頂点の原点からの距離の上限;
use blitz_math::メートル;

struct 頂点の距離の見本 {
    名前: &'static str,
    値: f32,
    受理するか: bool,
}

#[rustfmt::skip]
fn 頂点の距離の見本一覧() -> [頂点の距離の見本; 4] {
    [
        頂点の距離の見本 { 名前: "零", 値: 0.0, 受理するか: false },
        頂点の距離の見本 { 名前: "負", 値: -1.0, 受理するか: false },
        頂点の距離の見本 { 名前: "非数", 値: f32::NAN, 受理するか: false },
        頂点の距離の見本 { 名前: "無限大", 値: f32::INFINITY, 受理するか: false },
    ]
}

#[test]
fn 頂点の原点からの距離の上限は正の有限値だけを受け取る() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in 頂点の距離の見本一覧() {
        if (頂点の原点からの距離の上限::try_new(メートル::new(1.0) * 見本.値).is_ok()) != 見本.受理するか {
            失敗一覧.push(format!("見本「{}」: 結果が期待と違う", 見本.名前));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
