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
}
