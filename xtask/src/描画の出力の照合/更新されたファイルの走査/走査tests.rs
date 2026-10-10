use std::error::Error;
use std::fs::FileTimes;
use std::time::{Duration, SystemTime};

use blitz_file::{ディレクトリ名, ファイルの開き方, ファイル名, 相対ディレクトリパス};

use super::super::走査の範囲def::走査の範囲;
use super::更新されたファイルの走査;
use crate::試験の一時ディレクトリdef::試験の一時ディレクトリ;

#[test]
fn 起点より古いファイルを外し起点と同じ時刻のファイルを含める() -> Result<(), Box<dyn Error>> {
    let 一時 = 試験の一時ディレクトリ::try_new()?;
    let 範囲 = 走査の範囲::from木の根(一時.ディレクトリ().clone());
    let 起点 = SystemTime::UNIX_EPOCH + Duration::from_secs(120);
    for (名前, 時刻) in [("old.raw", 起点 - Duration::from_secs(60)), ("same.raw", 起点), ("new.raw", 起点 + Duration::from_secs(60))] {
        let パス = 一時.ディレクトリ().相対ファイルパスを繋ぐ(&相対ディレクトリパス::根().ファイル(ファイル名::new(名前)));
        パス.try_一時ファイル経由で書き込む(名前.as_bytes())?;
        ファイルの開き方::書き足す形.try_開く(&パス)?.set_times(FileTimes::new().set_modified(時刻))?;
    }
    let 走査 = 更新されたファイルの走査::try_木の下を走査する(&範囲, 起点)?;
    assert_eq!(走査.対象外にした本数(), 0);
    let 名前一覧: Vec<String> = 走査.見つけたファイルの表へ移す().keys().map(ToString::to_string).collect();
    assert_eq!(名前一覧, vec!["new.raw", "same.raw"]);
    Ok(())
}

#[test]
fn 対象の拡張子だけを含め照合の置き場と中間データを辿らない() -> Result<(), Box<dyn Error>> {
    let 一時 = 試験の一時ディレクトリ::try_new()?;
    let 範囲 = 走査の範囲::from木の根(一時.ディレクトリ().clone());
    let 対象の名前 = ["a.raw", "b.size", "c.hdr32", "d.depth32", "e.bin", "f.tsv", "g.csv", "h.txt"];
    for 名前 in 対象の名前.into_iter().chain(["絵.png", "data.json", "no_extension"]) {
        一時
            .ディレクトリ()
            .相対ファイルパスを繋ぐ(&相対ディレクトリパス::根().ファイル(ファイル名::new(名前)))
            .try_一時ファイル経由で書き込む(名前.as_bytes())?;
    }
    let 照合の置き場 = 範囲.照合の置き場().ディレクトリ().clone();
    let 中間データの置き場 = ["deps", "build", "incremental", ".fingerprint"].map(|名前| 一時.ディレクトリ().相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(ディレクトリ名::new(名前))));
    for 場所 in std::iter::once(照合の置き場).chain(中間データの置き場) {
        場所
            .相対ファイルパスを繋ぐ(&相対ディレクトリパス::根().ファイル(ファイル名::new("excluded.txt")))
            .try_親のディレクトリを作って一時ファイル経由で書き込む("対象外".as_bytes())?;
    }
    let 走査 = 更新されたファイルの走査::try_木の下を走査する(&範囲, SystemTime::UNIX_EPOCH)?;
    assert_eq!(走査.対象外にした本数(), 3);
    let 名前一覧: Vec<String> = 走査.見つけたファイルの表へ移す().keys().map(ToString::to_string).collect();
    assert_eq!(名前一覧, 対象の名前);
    Ok(())
}
