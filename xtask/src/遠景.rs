//! 第5段階の固定構図を提示色と深度へ書き出し、同じ条件の再撮影が一致することを確かめる入口。

#[path = "遠景/error.rs"]
mod error;
#[path = "遠景/judgment.rs"]
mod judgment;
#[path = "遠景/plan.rs"]
mod plan;
#[cfg(test)]
#[path = "遠景/計画tests.rs"]
mod 計画tests;
#[path = "遠景/provenance.rs"]
mod provenance;
#[path = "遠景/run.rs"]
mod run;

use std::process::ExitCode;

use crate::verify::検証の出力ルート;
use error::遠景構図の検収Error;
use plan::実行の別;

pub(crate) fn 遠景を撮影して判定する(引数一覧: &[String]) -> ExitCode {
    match try_検収する(&検証の出力ルート::fromリポジトリのルート(), 引数一覧) {
        Ok(要約) => {
            println!("[xtask] distant-view成功: {要約}");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] distant-view失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn try_検収する(出力ルート: &検証の出力ルート, 引数一覧: &[String]) -> Result<String, 遠景構図の検収Error> {
    let 別 = plan::try_引数を読む(引数一覧)?;
    if 別 == 実行の別::計画を表示する {
        return Ok(plan::計画を表示する());
    }
    if 別 == 実行の別::判定する {
        return judgment::try_判定する(出力ルート.置き場().遠景の検収());
    }
    if 別 == 実行の別::影を判定する {
        return judgment::try_影を判定する(出力ルート.置き場().遠景の検収());
    }
    if 別 == 実行の別::散布を判定する {
        return judgment::try_散布を判定する(出力ルート.置き場().遠景の検収());
    }
    if 別 == 実行の別::散布の対照を焼く {
        return crate::場所巡りのゲーム::マップの生成の確認::try_散布なしの対照を焼く(crate::場所巡りのマップの種::決定性検収の乱数の種, blitz_asset_compiler::世界の広がり::大規模世界の既定値()).map_err(遠景構図の検収Error::対照の焼き付けが失敗した);
    }
    let 由来 = crate::リリースビルド::try_計測用に構築する("distant-view")?;
    let 出力先 = 出力ルート.置き場().遠景の検収();
    let 条件 = 別.採取条件().ok_or_else(|| 遠景構図の検収Error::引数が不正(引数一覧.join(" ")))?;
    let 環境 = run::try_実行環境を作る(出力先.このディレクトリ().clone(), 条件.読むルート)?;
    let 結果 = run::try_固定構図を二回採る(&環境, &条件)?;
    provenance::try_由来を書く(出力先, &条件, &由来, &結果)?;
    Ok(format!("{結果}、由来を{}へ保存した", 出力先.このディレクトリ()))
}
