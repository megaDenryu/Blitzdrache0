//! @see 参照: `_doc/設計/エンジンのAPI/blitz_renderのAPI.md`「9. 局所可視性補正・時間再構成・自動露出」

#![allow(clippy::unwrap_used)]

use crate::局所可視性補正::*;

struct 可視度画像の見本 {
    名前: &'static str,
    件数: usize,
    受理するか: bool,
}

#[rustfmt::skip]
fn 可視度画像の見本一覧() -> [可視度画像の見本; 2] {
    [
        可視度画像の見本 { 名前: "要素が短い", 件数: 3, 受理するか: false },
        可視度画像の見本 { 名前: "正しい画像", 件数: 4, 受理するか: true },
    ]
}

#[test]
fn 可視度画像は寸法に合わない要素数を拒む() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in 可視度画像の見本一覧() {
        if (局所可視度画像::try_new(画像の寸法::try_new(2, 2).unwrap(), vec![局所可視度::遮蔽なし(); 見本.件数]).is_ok()) != 見本.受理するか {
            失敗一覧.push(format!("見本「{}」: 結果が期待と違う", 見本.名前));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
