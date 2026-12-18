//! @contract @see 描画の出力の照合の走査が、起点より古いファイルを外し、起点と同じ時刻のファイルを含めることを守る。起点は基準の表を書く直前の時刻であり、前の実行の残りを基準へ入れないための境目である。
//! 参照: `xtask/src/描画の出力の照合.rs` の冒頭の説明

use std::error::Error;
use std::fs::FileTimes;
use std::time::{Duration, SystemTime};

use blitz_file::{ファイルの開き方, ファイル名, 相対ディレクトリパス};

use crate::テストの一時ディレクトリdef::テストの一時ディレクトリ;
use crate::描画の出力の照合::更新されたファイルの走査::更新されたファイルの走査;
use crate::描画の出力の照合::走査の範囲def::走査の範囲;

#[test]
fn 更新されたファイルの走査は起点より古いファイルを外し起点と同じ時刻のファイルは含める() -> Result<(), Box<dyn Error>> {
    let 一時 = テストの一時ディレクトリ::try_new()?;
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
