//! 一時ファイル経由の書き込みの契約。内容を保存先へ置き、一時ファイルを残さず、一時ファイルへ書けなければ保存先の前の内容を残し、
//! 親のディレクトリの扱いに従うことを確かめる。

#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use crate::一時ファイル経由の書き込み;

// テストごとに別のディレクトリを、プロセスの番号を名前に入れてOSの一時ディレクトリの下へ作り直す。
fn テストディレクトリを作り直す(テストの名前: &str) -> PathBuf {
    let ディレクトリ = std::env::temp_dir().join(format!("blitz_file_{}_{テストの名前}", std::process::id()));
    if ディレクトリ.exists() {
        std::fs::remove_dir_all(&ディレクトリ).unwrap();
    }
    std::fs::create_dir_all(&ディレクトリ).unwrap();
    ディレクトリ
}

#[test]
fn 書いた内容が保存先に残り一時ファイルは残らない() {
    let ディレクトリ = テストディレクトリを作り直す("内容");
    let 保存先 = ディレクトリ.join("ファイル.bin");
    let 書き込み = 一時ファイル経由の書き込み::親のディレクトリを作らない書き込み;
    書き込み.try_書き込む(&保存先, b"first").unwrap();
    書き込み.try_書き込む(&保存先, b"second").unwrap();
    assert_eq!(std::fs::read(&保存先).unwrap(), b"second");
    assert!(!ディレクトリ.join("ファイル.bin.tmp").exists());
}

// 一時ファイルの名前の場所にディレクトリを置くと、一時ファイルへの書き込みが改名の前に失敗する。
#[test]
fn 一時ファイルへ書けずに失敗すると保存先の前の内容が残る() {
    let ディレクトリ = テストディレクトリを作り直す("前の内容");
    let 保存先 = ディレクトリ.join("ファイル.bin");
    let 書き込み = 一時ファイル経由の書き込み::親のディレクトリを作らない書き込み;
    書き込み.try_書き込む(&保存先, b"first").unwrap();
    let mut 一時ファイルの名前 = 保存先.clone().into_os_string();
    一時ファイルの名前.push(一時ファイル経由の書き込み::公開前の一時ファイル接尾辞());
    std::fs::create_dir(&一時ファイルの名前).unwrap();

    assert!(書き込み.try_書き込む(&保存先, b"second").is_err());

    assert_eq!(std::fs::read(&保存先).unwrap(), b"first");
}

#[test]
fn 作らない扱いでは親のディレクトリが無いと失敗し保存先を作らない() {
    let ディレクトリ = テストディレクトリを作り直す("作らない");
    let 保存先 = ディレクトリ.join("無い親").join("ファイル.bin");
    let 書き込み = 一時ファイル経由の書き込み::親のディレクトリを作らない書き込み;
    assert!(書き込み.try_書き込む(&保存先, b"x").is_err());
    assert!(!保存先.exists());
}

#[test]
fn 無ければ作る扱いでは親のディレクトリを作って書き込む() {
    let ディレクトリ = テストディレクトリを作り直す("作る");
    let 保存先 = ディレクトリ.join("無い親").join("ファイル.bin");
    let 書き込み = 一時ファイル経由の書き込み::親のディレクトリを作る書き込み;
    書き込み.try_書き込む(&保存先, b"x").unwrap();
    assert_eq!(std::fs::read(&保存先).unwrap(), b"x");
}
