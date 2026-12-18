//! @explain @purpose @see 段3aの動きベクトルの確認入口。シーン描画と空のパスが書いた動きベクトル画像を読み戻し、カメラを止めた実行では
//! 1画素ぶんの幅を超える画素が1つも無いこと、カメラを1フレームで動かした実行ではその画素が現れることを確かめる。
//!
//! 対で採るのは、片方だけでは「書かれていない」と「動いていないから零である」を区別できないためである。
//! 動きベクトルは色にも深度にも影響しないため、この画像を直に読む以外にその区別を付ける手立てが無い。
//!
//! 判定に使う量を1画素ぶんの正規化装置座標の幅に採るのは、その量が画面の寸法から一意に決まり、制定を要る
//! 閾値でないためである。解析導出との許容付きの比較は段3bの検収が持つ
//! (参照: `_doc/設計/時間再構成.md`「検収戦略(判断g)」)。

#[path = "動きベクトル/condition.rs"]
mod condition;
#[path = "動きベクトル/error.rs"]
mod error;
#[path = "動きベクトル/judgment.rs"]
mod judgment;
#[path = "動きベクトル/observation.rs"]
mod observation;
#[path = "動きベクトル/run.rs"]
mod run;

use crate::verify::コード健康診断の出力ルート;
use std::process::ExitCode;

use condition::条件;
use error::動きベクトルの検収Error;

pub fn 動きベクトルを確認する() -> ExitCode {
    let 出力ルート = コード健康診断の出力ルート::fromリポジトリのルート();
    match try_検収する(&出力ルート) {
        Ok(要約) => {
            println!("[xtask] motion-vector成功: {要約}");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] motion-vector失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn try_検収する(出力ルート: &コード健康診断の出力ルート) -> Result<String, 動きベクトルの検収Error> {
    crate::目視見本の世界の起動材料::try_目視見本世界を用意する(出力ルート).map_err(動きベクトルの検収Error::目視見本世界を用意できなかった)?;
    let 実行環境 = run::実行環境を作る(出力ルート);
    let 静止 = run::try_観測を採る(&実行環境, 条件::カメラを止める)?;
    let 移動 = run::try_観測を採る(&実行環境, 条件::カメラを動かす)?;
    judgment::check静止と移動の観測(&静止, &移動)?;
    Ok(format!(
        "静止は全画素{}のうち1画素の幅{:.6}を超えた画素0(最大{:.6})、移動は超えた画素{}(最大{:.6})、どちらも非有限画素0",
        静止.全画素数, 静止.一画素の幅, 静止.最大の大きさ, 移動.超えた画素数, 移動.最大の大きさ
    ))
}
