//! @explain 旧版のカタログから最新版への移行を確認する回帰テストの材料。受け取るのは個体数などの値、返すのはその値を持つ1件のカタログである。

#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use blitz_file::相対ファイルパス;

use crate::{アセットID, アセットメタデータ, ファイルに書くカタログ};

impl ファイルに書くカタログ {
    pub(crate) fn fromテスト用の植生チャンク1件の個体数(個体数: u64) -> Self {
        let mut カタログ = Self::empty();
        カタログ.詳細を登録する(
            アセットID::try_new("vegetation_chunk").unwrap(),
            相対ファイルパス::try_from斜線で区切った表記("vegetation_chunk.blitzasset").unwrap(),
            vec![PathBuf::from("assets/vegetation_world/archetype.gltf")],
            アセットメタデータ {
                頂点数: 24,
                インデックス数: 36,
                テクスチャ格納バイト数: 4,
                個体数,
                ..Default::default()
            },
        );
        カタログ
    }

    pub(crate) fn fromテスト用の村チャンク1件() -> Self {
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
