//! @see 参照: `_doc/設計/エンジンのAPI/blitz_renderのAPI.md`「8. クラスタ多光源」

#![allow(clippy::unwrap_used)]

use crate::クラスタ多光源::*;
use crate::シーンの描画寸法;
use crate::テストツール::クラスタ多光源test準備::検査用のクラスタ写像;
use blitz_math::メートル;

struct セルと写像の見本 {
    名前: &'static str,
    写像: クラスタ写像,
    受理するか: bool,
}

#[rustfmt::skip]
fn セルと写像の見本一覧() -> [セルと写像の見本; 2] {
    [
        セルと写像の見本 { 名前: "分割数が違う", 写像: クラスタ写像::try_new(クラスタ格子の分割数::try_new(1,1,1).unwrap(),シーンの描画寸法::new(64,64),クラスタの奥行き範囲::try_new(メートル::new(0.1),メートル::new(200.0)).unwrap(),視野の半角の正接::try_new(0.75,0.4).unwrap()).unwrap(), 受理するか: false },
        セルと写像の見本 { 名前: "分割数が同じ", 写像: 検査用のクラスタ写像(), 受理するか: true },
    ]
}

#[test]
fn クラスタ写像は別の分割数で検証したセルを拒む() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in セルと写像の見本一覧() {
        if (見本.写像.try_calcセルの錐台(クラスタ格子のセル添字::from横と縦と奥行き(15, 7, 23)).is_ok()) != 見本.受理するか {
            失敗一覧.push(format!("見本「{}」: 結果が期待と違う", 見本.名前));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
