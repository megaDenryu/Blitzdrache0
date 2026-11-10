//! エディターの連絡先の足場テスト。書いて読み直すと同じ連絡先になり、書いた連絡先のファイルを落とすとファイルが消えること、待って読むが2秒以内に書かれた連絡先を読み、書かれなければ無いまま終わり、版の断りは待たずに返すことを確かめる。マージの前に消す。

use std::time::{Duration, Instant};

use blitz_editor_core::{ディレクトリ名, プロジェクトの識別子, 相対ディレクトリパス, 絶対ディレクトリパス};
use blitz_editor_gateway::ポート番号;

use super::エディターの連絡先;
use super::エディターの連絡先のパスの宣言::エディターの連絡先のパス;
use super::連絡先のreaderrordef::連絡先のreadError;

// テストごとに別のフォルダーを、プロセスの番号とテストの名前を名前に入れて OS の一時ディレクトリの下へ作り直す。
fn 新しいフォルダー(テストの名前: &str) -> Result<絶対ディレクトリパス, String> {
    let 名前 = ディレクトリ名::try_new(format!("blitz_editor_連絡先_{}_{テストの名前}", std::process::id())).map_err(|失敗| format!("{失敗:?}"))?;
    let 一時ディレクトリ = 絶対ディレクトリパス::try_osの一時ディレクトリ().map_err(|失敗| format!("{失敗:?}"))?;
    let フォルダー = 一時ディレクトリ.相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(名前));
    フォルダー.try_中身ごと消す().map_err(|失敗| 失敗.to_string())?;
    フォルダー.try_ディレクトリを作る().map_err(|失敗| 失敗.to_string())?;
    Ok(フォルダー)
}

fn 新しい連絡先() -> Result<エディターの連絡先, String> {
    let ポート = ポート番号::try_new(40000).map_err(|失敗| 失敗.to_string())?;
    Ok(エディターの連絡先::from識別子とポート(プロジェクトの識別子::new(), ポート))
}

#[test]
fn 書いた連絡先は読み直すと同じで書いた値を落とすとファイルが消える() -> Result<(), String> {
    let フォルダー = 新しいフォルダー("往復")?;
    let 連絡先 = 新しい連絡先()?;
    let 書いたファイル = 連絡先.try_write(&フォルダー).map_err(|失敗| 失敗.to_string())?;
    let 読んだ連絡先 = エディターの連絡先::try_read(&フォルダー).map_err(|失敗| 失敗.to_string())?;
    assert_eq!(読んだ連絡先, 連絡先);
    drop(書いたファイル);
    let 消した後の結果 = エディターの連絡先::try_read(&フォルダー);
    assert!(matches!(消した後の結果, Err(連絡先のreadError::連絡先が無い)), "書いた値を落としても連絡先のファイルが残った: {消した後の結果:?}");
    Ok(())
}

#[test]
fn 待って読むは2秒以内に書かれた連絡先を読む() -> Result<(), String> {
    let フォルダー = 新しいフォルダー("待つ")?;
    let 連絡先 = 新しい連絡先()?;
    let 書く側のフォルダー = フォルダー.clone();
    let 書く側の連絡先 = 連絡先.clone();
    let 書く側 = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        書く側の連絡先.try_write(&書く側のフォルダー).map_err(|失敗| 失敗.to_string())
    });
    let 読んだ連絡先 = エディターの連絡先::try_待って読む(&フォルダー).map_err(|失敗| 失敗.to_string())?;
    assert_eq!(読んだ連絡先, 連絡先);
    let _書いたファイル = 書く側.join().map_err(|_| "連絡先を書くスレッドが止まった".to_owned())??;
    Ok(())
}

#[test]
fn 連絡先が書かれなければ2秒待って無いまま終わる() -> Result<(), String> {
    let フォルダー = 新しいフォルダー("書かれない")?;
    let 開始 = Instant::now();
    let 結果 = エディターの連絡先::try_待って読む(&フォルダー);
    assert!(matches!(結果, Err(連絡先のreadError::連絡先が無い)), "連絡先が無いと返らなかった: {結果:?}");
    assert!(開始.elapsed() >= Duration::from_millis(1500), "2秒近く待たずに返った");
    Ok(())
}

#[test]
fn 新しすぎる版の連絡先は版で断り待たずに返す() -> Result<(), String> {
    let フォルダー = 新しいフォルダー("新しすぎる版")?;
    let 内容 = r#"{"版": 2, "識別子": "00000000000000000000000000000000", "プロセスの番号": 1, "前に出す頼みのポート": 40000}"#;
    エディターの連絡先のパス::ルートから組み立てる(フォルダー.clone()).連絡先().try_一時ファイル経由で書き込む(内容.as_bytes()).map_err(|失敗| 失敗.to_string())?;
    let 開始 = Instant::now();
    let 結果 = エディターの連絡先::try_待って読む(&フォルダー);
    assert!(matches!(結果, Err(連絡先のreadError::版が読める範囲外(_))), "版で断らなかった: {結果:?}");
    assert!(開始.elapsed() < Duration::from_millis(1000), "待たずに返さなかった");
    Ok(())
}
