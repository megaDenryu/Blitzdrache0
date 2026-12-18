//! @explain @contract @coupled 縮小段の生成とBC1の符号化をつないだ入口の契約の回帰テスト。担当するのは、段の本数と段ごとのバイト数がエンジンの格納バイト数の算術と一致することである。

#![allow(clippy::unwrap_used)]

use blitz_engine::テクスチャの格納::{テクスチャ格納形式, 縮小段の寸法};
use blitz_engine::テクスチャデータ;

use crate::テストツール::bc1の符号化test準備::calc一様な段;
use crate::{try_rgba8の縮小段をbc1のバイト列へ符号化する, try_srgbの色の全段をbc1のバイト列へ符号化する};

#[test]
fn 全段のバイト数が段ごとの算術と一致する() {
    let 段 = テクスチャデータ {
        幅: 8,
        高さ: 8,
        rgba8: [30, 160, 220, 255].repeat(64),
    };
    let 全段 = try_srgbの色の全段をbc1のバイト列へ符号化する(&段).unwrap();
    let 長さ一覧: Vec<usize> = 全段.iter().map(Vec::len).collect();
    let 期待一覧: Vec<usize> = [(8, 8), (4, 4), (2, 2), (1, 1)]
        .into_iter()
        .map(|(幅, 高さ)| {
            let 寸法 = 縮小段の寸法::try_new(幅, 高さ).unwrap();
            usize::try_from(テクスチャ格納形式::BC1.try_calc縮小段の格納バイト数(寸法).unwrap()).unwrap()
        })
        .collect();
    assert_eq!(長さ一覧, 期待一覧);
}

struct 縮小段の寸法の見本 {
    名前: &'static str,
    幅: u32,
    高さ: u32,
}

#[rustfmt::skip]
fn 縮小段の寸法の見本一覧() -> [縮小段の寸法の見本; 5] {
    [
        縮小段の寸法の見本 { 名前: "ブロック1つちょうどの4x4", 幅: 4, 高さ: 4 },
        縮小段の寸法の見本 { 名前: "幅と高さが4の倍数でない5x3", 幅: 5, 高さ: 3 },
        縮小段の寸法の見本 { 名前: "ブロックより小さい1x1", 幅: 1, 高さ: 1 },
        縮小段の寸法の見本 { 名前: "ブロック16個の16x16", 幅: 16, 高さ: 16 },
        縮小段の寸法の見本 { 名前: "幅と高さが4の倍数でない7x9", 幅: 7, 高さ: 9 },
    ]
}

#[test]
fn 段のバイト数はエンジンの算術と一致する() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in 縮小段の寸法の見本一覧() {
        let 段 = calc一様な段(見本.幅, 見本.高さ, [10, 200, 30, 255]);
        let バイト列 = try_rgba8の縮小段をbc1のバイト列へ符号化する(&段).unwrap();
        let 期待 = テクスチャ格納形式::BC1.try_calc縮小段の格納バイト数(縮小段の寸法::try_new(見本.幅, 見本.高さ).unwrap()).unwrap();
        let 実際 = u64::try_from(バイト列.len()).unwrap();
        if 実際 != 期待 {
            失敗一覧.push(format!("見本「{}」: バイト数が {期待} のはずが {実際} になった", 見本.名前));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
