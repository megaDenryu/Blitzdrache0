//! 縮小段の生成とBC1の符号化をつないだ入口の契約の回帰テスト。担当するのは、段の本数と段ごとのバイト数がエンジンの格納バイト数の算術と一致することである。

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

#[test]
fn 段のバイト数はエンジンの算術と一致する() {
    for (幅, 高さ) in [(4, 4), (5, 3), (1, 1), (16, 16), (7, 9)] {
        let 段 = calc一様な段(幅, 高さ, [10, 200, 30, 255]);
        let バイト列 = try_rgba8の縮小段をbc1のバイト列へ符号化する(&段).unwrap();
        let 期待 = テクスチャ格納形式::BC1.try_calc縮小段の格納バイト数(縮小段の寸法::try_new(幅, 高さ).unwrap()).unwrap();
        assert_eq!(u64::try_from(バイト列.len()).unwrap(), 期待);
    }
}
