//! @explain `ファイル保管庫`の大域世界(構造・高さ格子)の保存往復テスト。

use crate::{プロジェクト保管庫, マザーハイトマップ, 世界の区画割り, 大域世界構造};

fn 区画割り例() -> 世界の区画割り {
    世界の区画割り {
        一辺のメートル: 1024.0,
        軸あたりチャンク数: 4,
        チャンクあたり格子解像度: 128,
    }
}

// @see 参照: `_doc/設計/ゲーム開発用エディター基盤.md`「判断2」
#[test]
fn 大域世界構造を保存して読み戻すと一致する() {
    let (_一時, 保管庫) = crate::テストツール::保管庫を作る("world_structure_roundtrip");
    let 構造 = 大域世界構造 { 区画割り: 区画割り例() };
    保管庫.try_大域世界の構造を検証して保存する(構造.clone()).unwrap();
    assert_eq!(保管庫.try_大域世界の構造を読む().unwrap(), Some(構造));
}

// @see 参照: `_doc/設計/ゲーム開発用エディター基盤.md`「判断2」
#[test]
fn マザーハイトマップを保存して読み戻すとバイト一致する() {
    let (_一時, 保管庫) = crate::テストツール::保管庫を作る("world_heightmap_storage_roundtrip");
    let 頂点数 = 区画割り例().try_マザーハイトマップの格子解像度().unwrap();
    let バイト長 = usize::try_from(頂点数).unwrap() * usize::try_from(頂点数).unwrap() * 4;
    let バイト列 = vec![7u8; バイト長];
    let 格子 = マザーハイトマップ::try_new(頂点数, バイト列.clone()).unwrap();
    保管庫.try_大域世界の高さ格子を検証して保存する(格子).unwrap();
    assert_eq!(保管庫.try_大域世界の高さ格子を読む().unwrap(), Some(バイト列));
}
