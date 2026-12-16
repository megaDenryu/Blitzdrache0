//! 本体・メタファイル・開いているタブ・自動保存の移動の契約。

use super::同じ実体の保存先のファイルを2つ開かない::{空の種類の名前, 空の種類を登録した開いているファイルの管理を作る};
use crate::{プロジェクトの操作, プロジェクトの項目, プロジェクトフォルダーの中のフォルダーの位置, 外の書き換えの扱い, 開いているファイルの管理};
use std::{fs, io, path::PathBuf};

pub(super) fn 根(管理: &開いているファイルの管理) -> PathBuf {
    管理.種類の登録簿とプロジェクトフォルダー().プロジェクトフォルダー().ディレクトリ().外部の道具へ渡すパス().to_owned()
}

pub(super) fn 行(管理: &開いているファイルの管理, 表記: &str) -> io::Result<プロジェクトの項目> {
    let 木 = 管理.種類の登録簿とプロジェクトフォルダー().try_readプロジェクトの中身()?;
    木.ファイルlist()
        .iter()
        .find(|行| 行.位置().to斜線で区切った表記() == 表記)
        .map(|行| プロジェクトの項目::ファイル(行.位置().clone()))
        .ok_or_else(|| io::Error::other("行がありません"))
}

#[test]
fn ファイルと親を動かして同じタブに保存し閉じてからごみ箱へ動かす() -> Result<(), Box<dyn std::error::Error>> {
    let mut 管理 = 空の種類を登録した開いているファイルの管理を作る("移動の契約");
    let 根 = 根(&管理);
    let 親 = プロジェクトフォルダーの中のフォルダーの位置::try_from親と名前(None, "素材")?;
    fs::create_dir(根.join("素材"))?;
    fs::write(根.join("素材.meta"), "親の識別子")?;
    let 保存先 = 管理.try_空いた名前でファイルを作る(&空の種類の名前, Some(&親), "新しい文書")?;
    let タブ = 管理.try_ファイルを開く(&空の種類の名前, 保存先)?.識別子();
    fs::write(根.join("素材/新しい文書.emptydoc.meta"), "文書の識別子")?;
    let 元 = 行(&管理, "素材/新しい文書.emptydoc")?;
    assert!(行(&管理, "素材/新しい文書.emptydoc.meta").is_err());
    管理.try_プロジェクトの操作を行う(&プロジェクトの操作::名前を変える(元, "丘.春".into()))?;
    let 元の親 = プロジェクトの項目::フォルダー(親);
    assert!(管理.try_プロジェクトの操作を行う(&プロジェクトの操作::確認して消す(元の親.clone())).is_err());
    管理.try_プロジェクトの操作を行う(&プロジェクトの操作::名前を変える(元の親, "山".into()))?;
    assert_eq!(fs::read_to_string(根.join("山.meta"))?, "親の識別子");
    let 文書 = 行(&管理, "山/丘.春.emptydoc")?;
    assert_eq!(文書.名前の欄の初めの値(), "丘.春");
    let 開いた = 管理.findファイルmut(タブ).ok_or("タブがありません")?;
    assert_eq!(開いた.保存先().相対パス().to斜線で区切った表記(), "山/丘.春.emptydoc");
    開いた.保存を頼む(外の書き換えの扱い::比べて断る);
    let 移動 = プロジェクトの操作::動かす(文書, None);
    assert!(管理.try_プロジェクトの操作を行う(&移動).is_err());
    管理.findファイルmut(タブ).ok_or("タブがありません")?.明示の保存を書き終えるまで待つ();
    assert_eq!(管理.apply書き終えた保存().len(), 1);
    管理.try_プロジェクトの操作を行う(&移動)?;
    管理.findファイルmut(タブ).ok_or("タブがありません")?.try_保存する(外の書き換えの扱い::比べて断る)?;
    assert!(!根.join("山/丘.春.emptydoc").exists());
    assert!(根.join("丘.春.emptydoc").is_file());
    let _ = 管理.閉じる(タブ);
    let 消す = プロジェクトの操作::確認して消す(行(&管理, "丘.春.emptydoc")?);
    管理.try_プロジェクトの操作を行う(&消す)?;
    assert!(!根.join("丘.春.emptydoc").exists());
    assert!(根.join(".blitz/ごみ箱/1/丘.春.emptydoc").is_file());
    assert_eq!(fs::read_to_string(根.join(".blitz/ごみ箱/1/丘.春.emptydoc.meta"))?, "文書の識別子");
    Ok(())
}

#[test]
fn 未登録の素材も自動保存もフォルダーごと別の場所に移せる() -> Result<(), Box<dyn std::error::Error>> {
    let mut 管理 = 空の種類を登録した開いているファイルの管理を作る("フォルダーの移動");
    let 根 = 根(&管理);
    for 名前 in ["甲", "乙"] {
        fs::create_dir(根.join(名前))?;
    }
    let 甲 = プロジェクトフォルダーの中のフォルダーの位置::try_from親と名前(None, "甲")?;
    let 乙 = プロジェクトフォルダーの中のフォルダーの位置::try_from親と名前(None, "乙")?;
    let 末尾の列 = ["", ".meta", ".blitzautosave", ".blitzsaved.blitzautosave"];
    for 末尾 in 末尾の列 {
        fs::write(根.join(format!("甲/空.png{末尾}")), 末尾)?;
    }
    管理.try_プロジェクトの操作を行う(&プロジェクトの操作::名前を変える(行(&管理, "甲/空.png")?, "森".into()))?;
    管理.try_プロジェクトの操作を行う(&プロジェクトの操作::動かす(プロジェクトの項目::フォルダー(甲), Some(乙)))?;
    for 末尾 in 末尾の列 {
        assert_eq!(fs::read_to_string(根.join(format!("乙/甲/森.png{末尾}")))?, 末尾);
    }
    Ok(())
}
