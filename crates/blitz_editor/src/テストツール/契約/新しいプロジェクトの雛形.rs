use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

use blitz_editor_core::{ディレクトリ名, 相対ディレクトリパス, 絶対ディレクトリパス};

use crate::プロジェクトの目印def::プロジェクトの目印;
use crate::プロジェクトの雛形def::新しいプロジェクトの雛形;

#[test]
fn 配布物の場所を知らなくても目印と初期設定を作れる() -> Result<(), Box<dyn std::error::Error>> {
    let 時刻 = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let 名前 = ディレクトリ名::try_new(format!("blitz_project_test_{}_{時刻}", std::process::id()))?;
    let フォルダー = 絶対ディレクトリパス::try_osの一時ディレクトリ()?.相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(名前));
    フォルダー.try_ディレクトリを作る()?;
    新しいプロジェクトの雛形::fromプロジェクトフォルダー(&フォルダー).try_write雛形と目印()?;
    let 目印を読めるか = プロジェクトの目印::fromプロジェクトフォルダー(&フォルダー).try_read().is_ok();
    let 項目: BTreeSet<_> = std::fs::read_dir(フォルダー.外部の道具へ渡すパス())?.map(|項目| 項目.map(|項目| 項目.file_name())).collect::<Result<_, _>>()?;
    フォルダー.try_中身ごと消す()?;
    assert!(目印を読めるか);
    assert_eq!(項目, [".gitattributes", ".gitignore", "プロジェクト.blitzproject", "素材"].into_iter().map(std::ffi::OsString::from).collect());
    Ok(())
}
