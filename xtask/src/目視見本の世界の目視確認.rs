//! @purpose @see 間接照明の絵をオーナーが目で確かめるための目視用の絵を撮る道具。金属度と粗さの水準ごとに並べた球と、実アセットの小物を置いた庭を、
//! 一日の代表4時刻で本番の描画経路へ通し、目視用のPNGを4枚書き出す。
//!
//! 機械が見るのは検証層の指摘が0件であることだけである。「間接照明の絵が現実らしいか」の判断は絵を見る人が行い、
//! 絵は自動露出(順3-IIb)をはじめとする今後の変更で動くことが分かっているため、画素の基準値を持たない。
//! 参照: `_doc/設計/放射輝度問い合わせ階層.md`「3-Ic-3bの実装」

#[path = "目視見本の世界の目視確認/error.rs"]
mod error;
#[path = "目視見本の世界の目視確認/run.rs"]
mod run;

use std::process::ExitCode;

use error::目視見本の絵の撮影Error;

use crate::acceptance::検収の実行名;
use crate::verify::コード健康診断の出力ルート;
use crate::一日の代表時刻::代表時刻一覧;

pub fn 目視見本の世界を目視確認する() -> ExitCode {
    match try_絵を撮る(&コード健康診断の出力ルート::fromリポジトリのルート()) {
        Ok(要約) => {
            println!("[xtask] terrain-visual成功: {要約}");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] terrain-visual失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn try_絵を撮る(出力ルート: &コード健康診断の出力ルート) -> Result<String, 目視見本の絵の撮影Error> {
    crate::目視見本の世界の起動材料::try_目視見本世界を用意する(出力ルート).map_err(目視見本の絵の撮影Error::目視見本世界を用意できなかった)?;
    let 実行環境 = run::try_実行環境を作る(出力ルート, 出力ルート.出力先().地形の目視().このディレクトリ().clone())?;

    let mut 絵の保存先一覧 = Vec::new();
    for 時刻 in &代表時刻一覧 {
        let 実行 = 実行環境.try_描いて読み戻す(検収の実行名::try_new(時刻.ファイル名)?, &run::時刻の起動指定を組み立てる(時刻.一日内秒))?;
        絵の保存先一覧.push(実行.書き出し先().try_to目視用の絵()?.to_string());
    }
    Ok(format!("4つの起動すべてで検証層の指摘0件。絵は{}", 絵の保存先一覧.join("と")))
}
