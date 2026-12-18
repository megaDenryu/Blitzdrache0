//! @explain @purpose @coupled 焼き上がった検証世界を歩行の器で開く工程。受け取るのは実行時アセットフォルダー、返すのは終了コードである。
//!
//! 起こし方をエディター世界の実プレイ(`dispatch/play/エディターの世界.rs`)と揃えるのは、1棟の確認で見える絵が
//! 実プレイで見える絵と同じでなければ、確認の意味が無いためである。世界のシーン名も同じであり、
//! 違うのは開く実行時アセットフォルダーだけである。

use std::process::ExitCode;

use blitz_file::絶対ディレクトリパス;

use crate::acceptance::{アプリの起こし方, アプリの起動指定, 世界を読ませて報告を採る実行環境, 実行時アセットルート, 検収の実行名, 検収シーン名};

const 実行名: 検収の実行名 = 検収の実行名::from定数("one_building_play");
const シーン名: 検収シーン名 = 検収シーン名::new("terrain_editor_world");

pub(super) fn 歩行の器で開く(出力ルート: 絶対ディレクトリパス) -> ExitCode {
    let 環境 = 世界を読ませて報告を採る実行環境::new(アプリの起こし方::毎回cargoにリリース版を構築させて起動する, 実行時アセットルート::fromディレクトリ(出力ルート));
    let 指定 = アプリの起動指定::シーンを決めて人が終えるまで描かせる(シーン名).値を持つ選択肢を足す("--game", "walk_only");
    match 環境.try_画面へ流したまま走らせる(実行名, &指定) {
        Ok(()) => ExitCode::SUCCESS,
        Err(誤り) => {
            eprintln!("[xtask] {誤り}");
            ExitCode::FAILURE
        }
    }
}
