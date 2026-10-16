//! ルートの作り方と外から渡されたファイルの作り方が、相対パスの起動引数もOSのディレクトリも実行ファイル置き場も絶対パスへ直し、空のパスとファイルを指さないパスを拒むことを確かめる。
#![allow(clippy::unwrap_used)]

use crate::{ディレクトリList, ルートの生成Error, 拡張子, 絶対ディレクトリパス, 絶対ファイルパス};

#[test]
fn 相対パスの起動引数は作業ディレクトリを基準にした絶対パスになる() {
    let ルート = 絶対ディレクトリパス::try_from起動引数("target/runtime_assets").unwrap();
    assert!(ルート.外部の道具へ渡すパス().is_absolute());
    assert!(ルート.外部の道具へ渡すパス().starts_with(std::env::current_dir().unwrap()));
}

#[test]
fn ダイアログで選ばれたものとosのディレクトリは絶対パスになる() {
    assert!(絶対ディレクトリパス::try_fromダイアログで選ばれたもの("選んだ").unwrap().外部の道具へ渡すパス().is_absolute());
    assert!(絶対ディレクトリパス::try_osの一時ディレクトリ().unwrap().外部の道具へ渡すパス().is_absolute());
    assert!(絶対ディレクトリパス::try_osのフォントのディレクトリ().unwrap().外部の道具へ渡すパス().is_absolute());
    assert!(絶対ディレクトリパス::try_osの利用者の設定の置き場().unwrap().外部の道具へ渡すパス().is_absolute());
}

#[test]
fn 空のパスはルートにならない() {
    assert_eq!(絶対ディレクトリパス::try_from起動引数("").err(), Some(ルートの生成Error::空である));
}

#[test]
fn 実行ファイル置き場はいま動いている実行ファイルが入っているディレクトリになる() {
    let 置き場 = 絶対ディレクトリパス::try_実行ファイル置き場().unwrap();
    let 実行ファイル = std::env::current_exe().unwrap();
    assert_eq!(Some(置き場.外部の道具へ渡すパス()), 実行ファイル.parent());
    assert_eq!(置き場.親のディレクトリ().unwrap().外部の道具へ渡すパス(), 実行ファイル.parent().unwrap().parent().unwrap());
}

#[test]
fn 起動引数のファイルは入っているディレクトリと名前に分かれ拡張子を後ろへ足せる() {
    let ファイル = 絶対ファイルパス::try_from起動引数("出力/frame").unwrap();
    assert!(ファイル.外部の道具へ渡すパス().is_absolute());
    assert_eq!(ファイル.名前の表記(), "frame");
    assert_eq!(ファイル.入っているディレクトリ().外部の道具へ渡すパス(), std::env::current_dir().unwrap().join("出力"));
    let 足したもの = ファイル.拡張子を足したファイル(拡張子::new("raw"));
    assert_eq!(足したもの.名前の表記(), "frame.raw");
    assert!(足したもの.拡張子を持つか(拡張子::new("raw")));
    assert!(!ファイル.拡張子を持つか(拡張子::new("raw")));
    assert_eq!(足したもの.拡張子を除いたファイル(), ファイル);
    assert_eq!(ファイル.拡張子を除いたファイル(), ファイル);
}

#[test]
fn ファイルの名前で終わらないパスはファイルにならない() {
    assert!(matches!(絶対ファイルパス::try_from起動引数("/"), Err(ルートの生成Error::ファイルを指さない { .. })));
    assert_eq!(絶対ファイルパス::try_fromダイアログで選ばれたもの("").err(), Some(ルートの生成Error::空である));
}

#[test]
fn 無い環境変数はルートにならない() {
    let 変数名 = "BLITZ_FILE_ROOT_TEST_VARIABLE_THAT_IS_NEVER_SET";
    assert_eq!(絶対ディレクトリパス::try_from環境変数(変数名).err(), Some(ルートの生成Error::環境変数が無い { 変数名: 変数名.to_string() }));
}

#[test]
fn ビルド時に埋め込んだパスはそのクレートのマニフェストのディレクトリになる() {
    let ディレクトリ = 絶対ディレクトリパス::try_fromビルド時に埋め込んだパス(env!("CARGO_MANIFEST_DIR")).unwrap();
    assert!(ディレクトリ.在るか());
    assert!(ディレクトリ.外部の道具へ渡すパス().ends_with("blitz_file"));
}

#[test]
fn 無い環境変数の並びは空である() {
    assert!(ディレクトリList::from環境変数("BLITZ_FILE_TEST_UNSET_VARIABLE_FOR_SEARCH_PATHS").into_iter().next().is_none());
}
