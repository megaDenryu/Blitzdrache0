//! glTF の外部参照をファイルとして読むときの境界を確かめる足場テスト。
#![allow(clippy::unwrap_used)]

use blitz_editor_core::{ディレクトリ名, 保存先, 相対ディレクトリパス, 相対ファイルパス, 絶対ディレクトリパス};

use super::{外部の参照の読み込みError, 読み込んだglTFファイル};
use crate::{ダイアログへの決め打ちの答え, ファイルの選び方, 取り込むglTFファイルの読み込みResult};

#[test]
fn gltfの決め打ちの答えではファイルを選ばない() {
    let 一時 = 絶対ディレクトリパス::try_osの一時ディレクトリ().unwrap();
    let ファイル = 一時.相対ファイルパスを繋ぐ(&相対ファイルパス::try_from斜線で区切った表記("blitz_f2_決め打ち.gltf").unwrap());
    let 選び方 = ファイルの選び方::ダイアログへの決め打ちの答えを使う(ダイアログへの決め打ちの答え::from保存先(保存先::new(ファイル)));
    assert!(matches!(選び方.取り込むgltfファイルを選んで読む(), 取り込むglTFファイルの読み込みResult::選ばなかった));
}

struct 一時フォルダー(絶対ディレクトリパス);

impl Drop for 一時フォルダー {
    fn drop(&mut self) {
        self.0.try_中身ごと消す().unwrap();
    }
}

#[test]
fn gltfの参照は選んだフォルダーの下だけから読む() {
    let 一時 = 絶対ディレクトリパス::try_osの一時ディレクトリ().unwrap();
    let 名前 = ディレクトリ名::try_new(format!("blitz_f2_参照_{}", std::process::id())).unwrap();
    let テスト = 一時フォルダー(一時.相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(名前)));
    let ディレクトリ = |表記| テスト.0.相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::try_from斜線で区切った表記(表記).unwrap());
    let 選んだフォルダー = ディレクトリ("選んだ");
    let 外 = ディレクトリ("選んだの外");
    let ファイル = |表記| テスト.0.相対ファイルパスを繋ぐ(&相対ファイルパス::try_from斜線で区切った表記(表記).unwrap());
    ファイル("選んだ/子/データ.bin").try_親のディレクトリを作って一時ファイル経由で書き込む(b"inside").unwrap();
    ファイル("選んだの外/データ.bin").try_親のディレクトリを作って一時ファイル経由で書き込む(b"outside").unwrap();
    let gltf = 読み込んだglTFファイル::fromファイルのパスとバイト列(&ファイル("選んだ/机.gltf"), Vec::new());

    assert_eq!(gltf.try_外部の参照を読む("子/データ.bin").unwrap(), b"inside");
    assert!(matches!(gltf.try_外部の参照を読む("無い.bin"), Err(外部の参照の読み込みError::読めない(_))));
    for 表記 in ["../選んだの外/データ.bin", "子\\データ.bin", "C:データ.bin"] {
        assert!(matches!(gltf.try_外部の参照を読む(表記), Err(外部の参照の読み込みError::相対パスの表記(_))));
    }

    let リンク = ディレクトリ("選んだ/外");
    assert_eq!(リンク.親のディレクトリ().unwrap(), 選んだフォルダー);
    #[cfg(windows)]
    let 作成 = std::os::windows::fs::symlink_dir(外.外部の道具へ渡すパス(), リンク.外部の道具へ渡すパス());
    #[cfg(unix)]
    let 作成 = std::os::unix::fs::symlink(外.外部の道具へ渡すパス(), リンク.外部の道具へ渡すパス());
    #[cfg(any(windows, unix))]
    match 作成 {
        Ok(()) => assert!(matches!(gltf.try_外部の参照を読む("外/データ.bin"), Err(外部の参照の読み込みError::フォルダーの外))),
        Err(理由) => eprintln!("フォルダーの外を指すリンクの確認を省略します。リンクを作れませんでした。{理由}"),
    }
}
