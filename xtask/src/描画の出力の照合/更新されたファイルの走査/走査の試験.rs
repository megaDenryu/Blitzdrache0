use std::error::Error;
use std::fs::{File, FileTimes};
use std::time::{Duration, SystemTime};

use super::super::走査の範囲の定義::走査の範囲;
use super::更新されたファイルの走査;
use crate::試験の一時ディレクトリの定義::試験の一時ディレクトリ;

#[test]
fn 起点より古いファイルを外し起点と同じ時刻のファイルを含める() -> Result<(), Box<dyn Error>> {
    let 一時 = 試験の一時ディレクトリ::作る()?;
    let 範囲 = 走査の範囲::木の根を指して作る(一時.外部の道具へ渡すパス().to_path_buf());
    let 起点 = SystemTime::UNIX_EPOCH + Duration::from_secs(120);
    for (名前, 時刻) in [("old.raw", 起点 - Duration::from_secs(60)), ("same.raw", 起点), ("new.raw", 起点 + Duration::from_secs(60))] {
        let パス = 一時.外部の道具へ渡すパス().join(名前);
        std::fs::write(&パス, 名前)?;
        File::options().write(true).open(パス)?.set_times(FileTimes::new().set_modified(時刻))?;
    }
    let 走査 = 更新されたファイルの走査::木の下を走査する(&範囲, 起点)?;
    assert_eq!(走査.対象外にした本数(), 0);
    let 名前一覧: Vec<String> = 走査.見つけたファイルの表へ移す().keys().map(ToString::to_string).collect();
    assert_eq!(名前一覧, vec!["new.raw", "same.raw"]);
    Ok(())
}

#[test]
fn 対象の拡張子だけを含め照合の置き場と中間データを辿らない() -> Result<(), Box<dyn Error>> {
    let 一時 = 試験の一時ディレクトリ::作る()?;
    let 範囲 = 走査の範囲::木の根を指して作る(一時.外部の道具へ渡すパス().to_path_buf());
    let 対象の名前 = ["a.raw", "b.size", "c.hdr32", "d.depth32", "e.bin", "f.tsv", "g.csv", "h.txt"];
    for 名前 in 対象の名前.into_iter().chain(["絵.png", "data.json", "no_extension"]) {
        std::fs::write(一時.外部の道具へ渡すパス().join(名前), 名前)?;
    }
    for 名前 in ["render_digest", "deps", "build", "incremental", ".fingerprint"] {
        let 場所 = 一時.外部の道具へ渡すパス().join(名前);
        std::fs::create_dir(&場所)?;
        std::fs::write(場所.join("excluded.txt"), "対象外")?;
    }
    let 走査 = 更新されたファイルの走査::木の下を走査する(&範囲, SystemTime::UNIX_EPOCH)?;
    assert_eq!(走査.対象外にした本数(), 3);
    let 名前一覧: Vec<String> = 走査.見つけたファイルの表へ移す().keys().map(ToString::to_string).collect();
    assert_eq!(名前一覧, 対象の名前);
    Ok(())
}
