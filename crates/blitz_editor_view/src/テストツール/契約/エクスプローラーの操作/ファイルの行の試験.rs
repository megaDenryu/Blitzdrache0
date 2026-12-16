//! フォルダーと違い、プレハブは開く操作と構造へ運ぶ操作も受ける。

use super::{中身, 左ボタン, 試験台, 試験結果};
use crate::{エクスプローラーから運ばれるプレハブ, エクスプローラーのパネルの求め, エクスプローラーの中身, プロジェクトの木::木に出すファイル, 記号};
use blitz_editor_core::{アセットの識別子, ファイルの拡張子, プロジェクトの操作, プロジェクトフォルダーからの相対パス, 自動保存の有無};
use egui::{DragAndDrop, Event, Key};

const 名前: &str = "家.blitzprefab";

fn プレハブのある木() -> Result<試験台, Box<dyn std::error::Error>> {
    let mut 台 = 試験台::新規()?;
    let 位置 = プロジェクトフォルダーからの相対パス::try_from斜線で区切った表記("青/家.blitzprefab", &ファイルの拡張子::new("blitzprefab"))?;
    let 識別子 = アセットの識別子::try_from表記("0123456789abcdef0123456789abcdef")?;
    let 運ぶもの = エクスプローラーから運ばれるプレハブ::new(識別子, 位置.clone());
    let 行 = 木に出すファイル::new(位置.into木のファイルの位置(), 自動保存の有無::無い, "プレハブ".into(), 記号::プレハブのファイル).with運べるプレハブ(運ぶもの);
    台.木.中身を受ける(エクスプローラーの中身::new(中身(&["青", "赤"])?.フォルダーlist().to_vec(), vec![行], 0));
    台.押す("青")?;
    台.描く(vec![]);
    Ok(台)
}

#[test]
fn ファイルを一度押すと親が場所になり二度続けて押すと開く() -> 試験結果 {
    let mut 台 = プレハブのある木()?;
    台.押す(名前)?;
    assert!(台.木.take求めlist().is_empty());
    assert_eq!(台.木.場所().フォルダー().ok_or("親がない")?.to斜線で区切った表記(), "青");
    台.押す(名前)?;
    assert!(matches!(台.木.take求めlist().as_slice(),[エクスプローラーのパネルの求め::ファイルを開く(位置)] if 位置.to斜線で区切った表記()=="青/家.blitzprefab"));
    Ok(())
}

#[test]
fn ファイルの入力は拡張子を除く() -> 試験結果 {
    let mut 台 = プレハブのある木()?;
    台.押す(名前)?;
    台.キーを押す(Key::F2);
    台.位置("家")?;
    台.描く(vec![Event::Text("校舎".into())]);
    台.キーを押す(Key::Enter);
    assert!(matches!(台.木.take求めlist().as_slice(),[エクスプローラーのパネルの求め::項目を扱う(プロジェクトの操作::名前を変える(元, 新))] if 元.to斜線で区切った表記()=="青/家.blitzprefab" && 新=="校舎"));
    Ok(())
}

#[test]
fn プレハブを運ぶ値を保ったままプロジェクトの直下へ移せる() -> 試験結果 {
    let mut 台 = プレハブのある木()?;
    let 元 = 台.位置(名前)?;
    let 先 = 台.位置("プロジェクトの直下")?;
    台.描く(vec![Event::PointerMoved(元), 左ボタン(元, true)]);
    台.描く(vec![Event::PointerMoved(先)]);
    let 運ぶもの = DragAndDrop::payload::<エクスプローラーから運ばれるプレハブ>(&台.本体).ok_or("プレハブを運んでいない")?;
    assert_eq!(運ぶもの.相対パス().to斜線で区切った表記(), "青/家.blitzprefab");
    assert_eq!(運ぶもの.参照先().to表記(), "0123456789abcdef0123456789abcdef");
    台.描く(vec![左ボタン(先, false)]);
    assert!(matches!(台.木.take求めlist().as_slice(),[エクスプローラーのパネルの求め::項目を扱う(プロジェクトの操作::動かす(元, None))] if 元.to斜線で区切った表記()=="青/家.blitzprefab"));
    Ok(())
}
