//! @see 参照: `_doc/設計/エンジンのAPI/blitz_renderのAPI.md`「8. クラスタ多光源」

#![allow(clippy::unwrap_used)]

use crate::クラスタ多光源::*;

struct 打ち切りの閾値の見本 {
    名前: &'static str,
    値: f32,
    受理するか: bool,
}

#[rustfmt::skip]
fn 打ち切りの閾値の見本一覧() -> [打ち切りの閾値の見本; 4] {
    [
        打ち切りの閾値の見本 { 名前: "零", 値: 0.0, 受理するか: false },
        打ち切りの閾値の見本 { 名前: "負", 値: -1.0, 受理するか: false },
        打ち切りの閾値の見本 { 名前: "無限大", 値: f32::INFINITY, 受理するか: false },
        打ち切りの閾値の見本 { 名前: "非数", 値: f32::NAN, 受理するか: false },
    ]
}

#[test]
fn クラスタの打ち切りの閾値は正の有限値を必要とする() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in 打ち切りの閾値の見本一覧() {
        if (打ち切りの閾値::try_new(見本.値).is_ok()) != 見本.受理するか {
            失敗一覧.push(format!("見本「{}」: 結果が期待と違う", 見本.名前));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
