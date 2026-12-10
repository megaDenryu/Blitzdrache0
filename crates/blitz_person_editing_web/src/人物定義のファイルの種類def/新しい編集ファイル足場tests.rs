//! 足場テスト: 新しい編集ファイルを保存した中身を、一時のプロジェクトフォルダーの `人物/` に置いて人物のフォルダーを読むと、誤りも警告も出ないことを確かめる。確かめ終えたら消す。

#![allow(clippy::unwrap_used)]

use blitz_editor_core::{プロジェクトフォルダー, ファイルの種類, 保存できるファイル, 絶対ディレクトリパス};
use blitz_person_editing_core::人物のフォルダー;

use super::人物定義のファイルの種類;

// 説明書の見本と同じ、4つの章と5つの時間帯を持つ進行の定義。
const 進行の定義の内容: &str = r#"{"リリースバージョン":0,"開発バージョン":0,"章":["港に着く","嵐の夜","灯台の明かりが消えた朝","見習いが灯守になる"],"時間帯":["夜明け前","朝","昼","夕方","夜"]}"#;

#[test]
fn 新しい編集ファイルを保存した中身は誤りも警告も出さずに読める() {
    let ディレクトリ = std::env::temp_dir().join(format!("blitz_person_editing_web_scaffold_{}", std::process::id()));
    std::fs::create_dir_all(ディレクトリ.join("人物")).unwrap();
    std::fs::create_dir_all(ディレクトリ.join("進行")).unwrap();
    std::fs::write(ディレクトリ.join("進行").join("進行の定義.json"), 進行の定義の内容).unwrap();
    let 新しいファイル = 人物定義のファイルの種類.新しい編集ファイル();
    std::fs::write(ディレクトリ.join("人物").join("新しい人物.blitzperson"), 新しいファイル.to保存の内容().バイト列()).unwrap();
    let プロジェクト = プロジェクトフォルダー::new(絶対ディレクトリパス::try_from起動引数(ディレクトリ.clone()).unwrap());

    let 結果 = 人物のフォルダー::fromプロジェクトフォルダー(&プロジェクト).try_読む();
    std::fs::remove_dir_all(&ディレクトリ).unwrap();

    let 読んだフォルダー = 結果.unwrap_or_else(|失敗| panic!("誤りが出た: {:?}", 失敗.問題list()));
    assert_eq!(読んだフォルダー.iter人物定義().len(), 1);
    let 警告list: Vec<String> = 読んだフォルダー.iter進行に照らした人物().flat_map(|人物| 人物.場面の警告list().iter().map(ToString::to_string).collect::<Vec<_>>()).collect();
    assert!(警告list.is_empty(), "警告が出た: {警告list:?}");
    assert!(読んだフォルダー.読み飛ばした区切りlist().is_empty());
}
