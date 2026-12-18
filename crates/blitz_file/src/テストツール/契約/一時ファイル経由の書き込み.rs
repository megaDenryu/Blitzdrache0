//! @explain @contract 一時ファイル経由の書き込みの契約。内容を保存先へ置き、一時ファイルを残さず、書き込みか改名に失敗すれば保存先の前の内容を残し、
//! 親のディレクトリの扱いに従うことを確認する。

#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use crate::一時ファイル経由の書き込み;

// @explain テストごとに別のディレクトリを、プロセス番号を名前に入れてOSの一時ディレクトリの下へ作り直す。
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
    assert_eq!(ディレクトリの中の名前list(&ディレクトリ), ["ファイル.bin"]);
}

// @explain @purpose @external 一時ファイルの名前に頼らず、保存先を共有を許さない開き方で開いたままにして、改名を失敗させる。
// 改名は保存先を置き換えるので、保存先を開いている間は置き換えられない。失敗の後に、保存先の前の内容が残り、一時ファイルが残らない。
// このテストは、保存先を共有を許さずに開いているので、一時ファイルを介さず保存先へ直接書く作りでも失敗する。一時ファイルを介して置き換えることは守らない。
#[cfg(windows)]
#[test]
fn 改名に失敗すると保存先の前の内容が残り一時ファイルも残らない() {
    let ディレクトリ = テストディレクトリを作り直す("前の内容");
    let 保存先 = ディレクトリ.join("ファイル.bin");
    let 書き込み = 一時ファイル経由の書き込み::親のディレクトリを作らない書き込み;
    書き込み.try_書き込む(&保存先, b"first").unwrap();
    let 共有を許さずに開いた保存先のファイル = 保存先を共有を許さずに開く(&保存先);

    assert!(書き込み.try_書き込む(&保存先, b"second").is_err());

    drop(共有を許さずに開いた保存先のファイル);
    assert_eq!(std::fs::read(&保存先).unwrap(), b"first");
    assert_eq!(ディレクトリの中の名前list(&ディレクトリ), ["ファイル.bin"]);
}

// @explain 保存先を、ほかのどんな開き方も許さずに読み取りで開く。開いている間、保存先は置き換えも削除もできない。
#[cfg(windows)]
fn 保存先を共有を許さずに開く(保存先: &std::path::Path) -> std::fs::File {
    use std::os::windows::fs::OpenOptionsExt;
    std::fs::OpenOptions::new().read(true).share_mode(0).open(保存先).unwrap()
}

// @explain ディレクトリの直下の名前を並べ替えて返す。
fn ディレクトリの中の名前list(ディレクトリ: &std::path::Path) -> Vec<String> {
    let mut 名前list: Vec<String> = std::fs::read_dir(ディレクトリ).unwrap().map(|項目| 項目.unwrap().file_name().to_string_lossy().into_owned()).collect();
    名前list.sort();
    名前list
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
