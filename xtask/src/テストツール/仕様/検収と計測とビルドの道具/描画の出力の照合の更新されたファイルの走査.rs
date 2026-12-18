//! @contract @purpose @see 描画の出力の照合が走査する対象を、生の画素と数値の表の拡張子のファイルに限り、PNG などの対象外のファイルと、基準の表のフォルダーと cargo の中間データの下を辿らないことを守る。辿ると、画像の PNG のように回ごとに変わる出力が基準へ入り、照合が描画の変化と無関係に落ちる。
//! 参照: `xtask/src/描画の出力の照合.rs` の冒頭の説明

use std::error::Error;
use std::time::SystemTime;

use blitz_file::{ディレクトリ名, ファイル名, 相対ディレクトリパス};

use crate::テストの一時ディレクトリdef::テストの一時ディレクトリ;
use crate::描画の出力の照合::更新されたファイルの走査::更新されたファイルの走査;
use crate::描画の出力の照合::走査の範囲def::走査の範囲;

#[test]
fn 更新されたファイルの走査は生の画素と数値の表の拡張子のファイルだけを対象にし対象外のファイルと基準の表の配置先とcargoの中間データの下は辿らない() -> Result<(), Box<dyn Error>> {
    let 一時 = テストの一時ディレクトリ::try_new()?;
    let 範囲 = 走査の範囲::from木の根(一時.ディレクトリ().clone());
    let 対象の名前 = ["a.raw", "b.size", "c.hdr32", "d.depth32", "e.bin", "f.tsv", "g.csv", "h.txt"];
    for 名前 in 対象の名前.into_iter().chain(["絵.png", "data.json", "no_extension"]) {
        一時
            .ディレクトリ()
            .相対ファイルパスを繋ぐ(&相対ディレクトリパス::根().ファイル(ファイル名::new(名前)))
            .try_一時ファイル経由で書き込む(名前.as_bytes())?;
    }
    let 照合先 = 範囲.照合先().ディレクトリ().clone();
    let 中間データフォルダー = ["deps", "build", "incremental", ".fingerprint"].map(|名前| 一時.ディレクトリ().相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(ディレクトリ名::new(名前))));
    for 場所 in std::iter::once(照合先).chain(中間データフォルダー) {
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
