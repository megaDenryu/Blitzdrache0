//! @explain @purpose @see 段3bの検収入口。目視見本の庭を時間再構成付きで描き、履歴を無効にした直後の1フレーム目が今のフレームの色と
//! 画素で一致すること、同じ条件の2実行が同じ結果を出すこと、静止カメラでのフレーム間差分がどこまで落ちるかを見る。
//!
//! 2回走らせるのは決定性のためである。画素内ずらしの列が決定的であり、フレーム数の決まった実行はカメラを1度も
//! 動かさないため、同じ起動指定の2実行は同じ絵を出さなければならない
//! (`参照: _doc/設計/時間再構成.md`「検収戦略(判断g)」の5)。
//!
//! 静止カメラの安定化だけは判定値を持たない観測である。画素内ずらしが回り続けるため、定常状態は1つの絵へ止まる
//! 不動点でなく列の長さを周期とする周期軌道になる。閾値は実測からオーナーが制定するため、この入口は最大と
//! 最後の1周ぶんの値を並べるところまでを行う。
//!
//! 合成した入力の注入によるCPU正本との突き合わせは、別の1回の実行として先に走らせる。4枚とも検収が決めた値へ
//! 差し替わるため焼き上げの進み具合に依存せず、短い本数で足りる。許容の根拠は`injection`が持つ。

#[path = "時間再構成/error.rs"]
mod error;
#[path = "時間再構成/injection.rs"]
mod injection;
#[path = "時間再構成/judgment.rs"]
mod judgment;
#[path = "時間再構成/observation.rs"]
mod observation;
#[path = "時間再構成/run.rs"]
mod run;
#[path = "時間再構成/報告の行の読み取り.rs"]
mod 報告の行の読み取り;

use crate::verify::コード健康診断の出力ルート;
use std::process::ExitCode;

use error::時間再構成の検収Error;

pub fn 時間再構成を確認する() -> ExitCode {
    let 出力ルート = コード健康診断の出力ルート::fromリポジトリのルート();
    match try_検収する(&出力ルート) {
        Ok(要約) => {
            println!("[xtask] temporal-reconstruction成功: {要約}");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] temporal-reconstruction失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn try_検収する(出力ルート: &コード健康診断の出力ルート) -> Result<String, 時間再構成の検収Error> {
    crate::目視見本の世界の起動材料::try_目視見本世界を用意する(出力ルート).map_err(時間再構成の検収Error::目視見本世界を用意できなかった)?;
    let 実行環境 = run::実行環境を作る(出力ルート);
    let 注入 = injection::try_取り出して判定する(&run::try_合成入力の観測を採る(&実行環境)?)?;
    let 一回目 = observation::try_取り出す(&run::try_観測を採る(&実行環境, run::一回目の実行名, "1回目")?)?;
    let 二回目 = observation::try_取り出す(&run::try_観測を採る(&実行環境, run::二回目の実行名, "2回目")?)?;
    judgment::check一回目と二回目の観測が一致すること(&一回目, &二回目)?;
    Ok(format!("{}、{}", 注入.to要約(), 一回目.to要約()))
}
