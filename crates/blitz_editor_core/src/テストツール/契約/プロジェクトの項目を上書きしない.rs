//! 既存の内容や開いている保存先があれば、黙って置き換えない。

use super::プロジェクトの項目を一緒に動かす::{根, 行};
use super::同じ実体の保存先のファイルを2つ開かない::{空の種類の名前, 空の種類を登録した開いているファイルの管理を作る};
use crate::{プロジェクトの操作, プロジェクトの項目, プロジェクトフォルダーの中のフォルダーの位置};
use std::fs;

#[test]
fn 横にあるファイルも未保存のタブも新しい名前から外す() -> Result<(), Box<dyn std::error::Error>> {
    let mut 管理 = 空の種類を登録した開いているファイルの管理を作る("名前を選ぶ");
    let 根 = 根(&管理);
    fs::write(根.join("稿.emptydoc.meta"), "残す")?;
    fs::write(根.join("稿 1.emptydoc.blitzautosave"), "戻す")?;
    let 保存先 = 管理.種類の登録簿とプロジェクトフォルダー().try_toプロジェクトフォルダーの下の保存先(&空の種類の名前, "稿 2.emptydoc")?;
    管理.try_新しいファイルを作る(&空の種類の名前, 保存先)?;
    let 作った = 管理.try_空いた名前でファイルを作る(&空の種類の名前, None, "稿")?;
    assert_eq!(作った.相対パス().to斜線で区切った表記(), "稿 3.emptydoc");
    let 元 = 行(&管理, "稿 3.emptydoc")?;
    for 名前 in ["稿", "稿 1", "稿 2", "../他", "別/名前", "別\\名前", ".", ".blitz", "", "末尾.", "先:別", "NUL"] {
        assert!(管理.try_プロジェクトの操作を行う(&プロジェクトの操作::名前を変える(元.clone(), 名前.to_owned())).is_err(), "{名前}");
    }
    assert!(根.join("稿 3.emptydoc").is_file());
    assert_eq!(fs::read_to_string(根.join("稿.emptydoc.meta"))?, "残す");
    assert_eq!(fs::read_to_string(根.join("稿 1.emptydoc.blitzautosave"))?, "戻す");
    let 新規 = プロジェクトの操作::フォルダーを作る(None);
    管理.try_プロジェクトの操作を行う(&新規)?;
    assert_eq!(管理.try_プロジェクトの操作を行う(&新規)?.0.as_deref(), Some("新しいフォルダー 1"));
    Ok(())
}

#[test]
fn 別のフォルダーや自分の中へ上書きできない() -> Result<(), Box<dyn std::error::Error>> {
    let mut 管理 = 空の種類を登録した開いているファイルの管理を作る("上書き禁止");
    let 根 = 根(&管理);
    fs::create_dir_all(根.join("甲/子"))?;
    fs::create_dir(根.join("乙"))?;
    fs::write(根.join("甲.meta"), "残す")?;
    let 甲 = プロジェクトフォルダーの中のフォルダーの位置::try_from親と名前(None, "甲")?;
    let 子 = プロジェクトフォルダーの中のフォルダーの位置::try_from親と名前(Some(&甲), "子")?;
    let 元 = プロジェクトの項目::フォルダー(甲);
    assert!(管理.try_プロジェクトの操作を行う(&プロジェクトの操作::動かす(元.clone(), Some(子))).is_err());
    assert!(管理.try_プロジェクトの操作を行う(&プロジェクトの操作::名前を変える(元, "乙".into())).is_err());
    assert!(根.join("甲/子").is_dir());
    assert_eq!(fs::read_to_string(根.join("甲.meta"))?, "残す");
    Ok(())
}

#[cfg(unix)]
#[test]
fn リンクをたどって移動も削除も作成もしない() -> Result<(), Box<dyn std::error::Error>> {
    use std::os::unix::fs::symlink;
    let mut 管理 = 空の種類を登録した開いているファイルの管理を作る("リンクをたどらない");
    let 根 = 根(&管理);
    fs::write(根.join("本文"), "残す")?;
    let 元 = 行(&管理, "本文")?;
    symlink(根.join("無い"), 根.join("別"))?;
    symlink(&根, 根.join("参照"))?;
    symlink(&根, 根.join(".blitz"))?;
    let 親 = プロジェクトフォルダーの中のフォルダーの位置::try_from親と名前(None, "参照")?;
    assert!(管理.try_プロジェクトの操作を行う(&プロジェクトの操作::名前を変える(元.clone(), "別".into())).is_err());
    assert!(管理.try_プロジェクトの操作を行う(&プロジェクトの操作::動かす(元.clone(), Some(親.clone()))).is_err());
    assert!(管理.try_空いた名前でファイルを作る(&空の種類の名前, Some(&親), "別").is_err());
    assert!(管理.try_プロジェクトの操作を行う(&プロジェクトの操作::確認して消す(元)).is_err());
    assert_eq!(fs::read_to_string(根.join("本文"))?, "残す");
    Ok(())
}
