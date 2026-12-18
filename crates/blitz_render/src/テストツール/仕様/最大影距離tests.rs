//! @see 参照: `_doc/設計/エンジンのAPI/blitz_renderのAPI.md`「6. 光・影の多段・点光源の影」

#![allow(clippy::unwrap_used)]

use crate::cascade::{明示の距離区分境界, 距離区分の割り当て};
use blitz_math::メートル;

struct 最大影距離の見本 {
    名前: &'static str,
    最大影距離: f32,
    受理するか: bool,
}

#[rustfmt::skip]
fn 最大影距離の見本一覧() -> [最大影距離の見本; 3] {
    [
        最大影距離の見本 { 名前: "境界と同じ", 最大影距離: 1000.0, 受理するか: false },
        最大影距離の見本 { 名前: "境界より手前", 最大影距離: 900.0, 受理するか: false },
        最大影距離の見本 { 名前: "境界より奥", 最大影距離: 1000.1, 受理するか: true },
    ]
}

#[test]
fn 明示の距離区分境界は最大影距離未満でなければならない() {
    let mut 失敗list = Vec::new();
    for 見本 in 最大影距離の見本一覧() {
        if (距離区分の割り当て::try_from明示の境界と最大影距離(明示の距離区分境界::try_new([25.0, 100.0, 1000.0].map(メートル::new)).unwrap(), メートル::new(見本.最大影距離)).is_ok()) != 見本.受理するか
        {
            失敗list.push(format!("見本「{}」: 結果が期待と違う", 見本.名前));
        }
    }
    assert!(失敗list.is_empty(), "{}", 失敗list.join("\n"));
}
