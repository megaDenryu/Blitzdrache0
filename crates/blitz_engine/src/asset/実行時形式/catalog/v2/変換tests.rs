//! 版2で焼かれたカタログが最新版のメタデータへ変換されて読めることの検査。版2の書き出しは検査だけが持つため、材料もここで作る。
//! 版2の展開済みテクスチャバイト数と版3のテクスチャ格納バイト数は、全テクスチャが非圧縮だった版2では同じ値であるため、変換は恒等である。

#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use blitz_file::相対ファイルパス;

use super::super::super::{try_実行時アセットを格納する, アセット形式版, 実行時アセットKind};
use crate::asset::実行時形式::try_実行時形式からカタログを読む;
use crate::asset::{アセットID, アセットメタデータ, ファイルに書くカタログ};

impl ファイルに書くカタログ {
    fn from試験の村チャンク1件() -> Self {
        let mut カタログ = Self::empty();
        カタログ.詳細を登録する(
            アセットID::try_new("village_chunk").unwrap(),
            相対ファイルパス::try_from斜線で区切った表記("village_chunk.blitzasset").unwrap(),
            vec![PathBuf::from("assets/village/prop.gltf")],
            アセットメタデータ {
                頂点数: 24,
                インデックス数: 36,
                テクスチャ格納バイト数: 64,
                個体数: 8,
                ..Default::default()
            },
        );
        カタログ
    }
}

#[test]
fn 版2のカタログのテクスチャ格納バイト数をそのまま最新版へ写して読む() {
    let 内容 = super::write::カタログ内容を書く(&ファイルに書くカタログ::from試験の村チャンク1件()).unwrap();
    let バイト列 = try_実行時アセットを格納する(アセット形式版::V2, 実行時アセットKind::カタログ, &内容).unwrap();
    let 読み取り = try_実行時形式からカタログを読む(&バイト列).unwrap();
    let id = アセットID::try_new("village_chunk").unwrap();
    let メタデータ = 読み取り.項目を参照する(&id).unwrap().メタデータ();
    assert_eq!(メタデータ.テクスチャ格納バイト数, 64);
    assert_eq!(メタデータ.個体数, 8);
}

#[test]
fn 最新版の形式版は4である() {
    let 最新版 = crate::asset::try_カタログを実行時形式へ格納する(&ファイルに書くカタログ::from試験の村チャンク1件()).unwrap();
    assert_eq!(最新版[8..12], アセット形式版::V4.番号().to_le_bytes());
}
