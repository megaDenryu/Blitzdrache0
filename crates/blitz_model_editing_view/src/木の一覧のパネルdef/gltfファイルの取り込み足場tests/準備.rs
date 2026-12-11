//! glTF の取り込みの足場テストで使うプロジェクトフォルダーとファイル。
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use blitz_editor_core::{
    ディレクトリ名, ファイルの種類, ファイルの種類の登録簿のビルダー, プロジェクトフォルダー, 使用中のプロジェクトフォルダー, 履歴の上限の件数, 相対ディレクトリパス, 相対ファイルパス, 絶対ディレクトリパス, 絶対ファイルパス, 自動保存の使い方,
    開いているファイルの知らせの受け手, 開いているファイルの管理, 開いている編集ファイルの識別子,
};
use blitz_editor_view::読み込んだglTFファイル;
use blitz_prefab_editing_core::プレハブの種類;

struct 何もしない知らせの受け手;

impl 開いているファイルの知らせの受け手 for 何もしない知らせの受け手 {
    fn on開いているファイルの知らせ(&self) {}
}

pub(super) struct 一時フォルダー(絶対ディレクトリパス);

impl Drop for 一時フォルダー {
    fn drop(&mut self) {
        self.0.try_中身ごと消す().unwrap();
    }
}

impl 一時フォルダー {
    pub(super) fn 作る(テスト: &str) -> Self {
        let 名前 = ディレクトリ名::try_new(format!("blitz_f2_{}_{テスト}", std::process::id())).unwrap();
        let 相対 = 相対ディレクトリパス::根().ディレクトリ(名前);
        let フォルダー = 絶対ディレクトリパス::try_osの一時ディレクトリ().unwrap().相対ディレクトリパスを繋ぐ(&相対);
        フォルダー.try_ディレクトリを作る().unwrap();
        Self(フォルダー)
    }

    pub(super) fn プレハブを開く(&self) -> (開いているファイルの管理, 開いている編集ファイルの識別子) {
        let 登録簿 = ファイルの種類の登録簿のビルダー::default().with種類(プレハブの種類).try_into登録簿().unwrap();
        let 使用中 = 使用中のプロジェクトフォルダー::try_new(プロジェクトフォルダー::new(self.0.clone()), 自動保存の使い方::使わない).unwrap();
        let mut 管理 = 開いているファイルの管理::from履歴の上限と登録簿と使用中のプロジェクトフォルダー(履歴の上限の件数::try_new(8).unwrap(), 登録簿, 使用中, Arc::new(何もしない知らせの受け手));
        let 種類 = プレハブの種類.種類の名前();
        let 保存先 = 管理.種類の登録簿とプロジェクトフォルダー().try_toプロジェクトフォルダーの下の保存先(&種類, "test.blitzprefab").unwrap();
        let ファイル = 管理.try_新しいファイルを作る(&種類, 保存先).unwrap().識別子();
        (管理, ファイル)
    }

    fn ファイル(&self, 表記: &str) -> 絶対ファイルパス {
        self.0.相対ファイルパスを繋ぐ(&相対ファイルパス::try_from斜線で区切った表記(表記).unwrap())
    }

    pub(super) fn 読んだファイル(&self, 表記: &str, バイト列: Vec<u8>) -> 読み込んだglTFファイル {
        読み込んだglTFファイル::fromファイルのパスとバイト列(&self.ファイル(表記), バイト列)
    }

    pub(super) fn 参照するバッファを消す(&self) {
        self.ファイル("data.bin").try_無ければ良しとして消す().unwrap();
    }

    pub(super) fn 外部の参照を持つgltfを用意する(&self, mut 頂点: Vec<u8>) -> 読み込んだglTFファイル {
        頂点.extend([0.0_f32, 0.0, 1.0, 0.0, 0.0, 1.0].into_iter().flat_map(f32::to_le_bytes));
        self.ファイル("data.bin").try_一時ファイル経由で書き込む(&頂点).unwrap();
        self.ファイル("画像/白 色.png").try_親のディレクトリを作って一時ファイル経由で書き込む(&[137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 16, 73, 68, 65, 84, 120, 1, 1, 5, 0, 250, 255, 0, 255, 255, 255, 255, 9, 251, 3, 253, 163, 209, 73, 10, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130]).unwrap();
        let gltf = br#"{
            "asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],
            "meshes":[{"primitives":[{"attributes":{"POSITION":0,"TEXCOORD_0":1},"material":0}]}],
            "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]},{"bufferView":1,"componentType":5126,"count":3,"type":"VEC2"}],
            "bufferViews":[{"buffer":0,"byteLength":36},{"buffer":1,"byteOffset":36,"byteLength":24}],
            "buffers":[{"uri":"data.bin","byteLength":60},{"uri":"data.bin","byteLength":60}],
            "images":[{"uri":"%E7%94%BB%E5%83%8F/%E7%99%BD%20%E8%89%B2.png"}],"textures":[{"source":0}],
            "materials":[{"pbrMetallicRoughness":{"baseColorTexture":{"index":0}}}]
        }"#.to_vec();
        self.ファイル("三角形.gltf").try_一時ファイル経由で書き込む(&gltf).unwrap();
        let パス = self.ファイル("三角形.gltf");
        読み込んだglTFファイル::fromファイルのパスとバイト列(&パス, パス.try_readバイト列().unwrap())
    }
}
