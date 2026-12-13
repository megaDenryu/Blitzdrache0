#![allow(clippy::unwrap_used)]

use std::io::ErrorKind;
use std::sync::atomic::{AtomicUsize, Ordering};

use blitz_editor_core::{ディレクトリ名, パスの木, プロジェクトフォルダー, 保存できるファイル, 保存先, 相対ディレクトリパス, 絶対ディレクトリパス};

use super::読んだプレハブ;
use crate::{アセットの識別子, プレハブ};

パスの木! {
    /// 読み込みの足場テストが作るプロジェクトのパス。
    読み込みのテストのパス {
        /// 保存の形式を満たすプレハブ。
        読めるプレハブ: ファイル = "a.blitzprefab",
        /// 保存の形式を満たさないファイル。
        壊れたプレハブ: ファイル = "b.blitzprefab",
    }
}

#[test]
fn 読めるプレハブと壊れたファイルが同居するプロジェクトの読み込み足場tests() {
    let 一時 = 一時フォルダー::new();
    let パス = 読み込みのテストのパス::ルートから組み立てる(一時.0.clone());
    let 識別子 = アセットの識別子::try_from表記("10000000000000000000000000000000").unwrap();
    let プレハブ = プレハブ::fromアセットの識別子(識別子);
    保存先::new(パス.読めるプレハブ().clone()).try_write保存の内容(&プレハブ.to保存の内容()).unwrap();
    パス.壊れたプレハブ().try_親のディレクトリを作って一時ファイル経由で書き込む(b"broken prefab").unwrap();

    let 読み込み = 読んだプレハブ::readプロジェクトフォルダー(&プロジェクトフォルダー::new(一時.0.clone()));
    let [読めた] = 読み込み.プレハブlist() else {
        panic!("読めたプレハブは1件であること");
    };
    assert_eq!(読めた.アセットの識別子(), 識別子);
    let [失敗] = 読み込み.読み込みの失敗list() else {
        panic!("読み込みの失敗は1件であること");
    };
    assert_eq!(失敗.パス(), パス.壊れたプレハブ().外部の道具へ渡すパス());
    assert!(!失敗.理由().is_empty());
}

struct 一時フォルダー(絶対ディレクトリパス);

impl 一時フォルダー {
    fn new() -> Self {
        static 連番: AtomicUsize = AtomicUsize::new(0);
        let ルート = 絶対ディレクトリパス::try_osの一時ディレクトリ().unwrap();
        loop {
            let 名前 = format!("blitz-read-prefab-{}-{}", std::process::id(), 連番.fetch_add(1, Ordering::Relaxed));
            let 名前 = ディレクトリ名::try_new(名前).unwrap();
            let パス = ルート.相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(名前));
            match std::fs::create_dir(パス.外部の道具へ渡すパス()) {
                Ok(()) => return Self(パス),
                Err(原因) if 原因.kind() == ErrorKind::AlreadyExists => continue,
                Err(原因) => panic!("読み込みの一時フォルダーを作れなかった。{原因}"),
            }
        }
    }
}

impl Drop for 一時フォルダー {
    fn drop(&mut self) {
        let _ = self.0.try_中身ごと消す();
    }
}
