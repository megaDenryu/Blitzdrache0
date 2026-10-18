//! 第4段階の標準Zと逆Zの移行検収。反転前の対照を保存し、同じ構図の反転後候補と意味で比較する。

#[path = "逆向き深度/compare.rs"]
pub(crate) mod compare;
#[path = "逆向き深度/error.rs"]
pub(crate) mod error;
#[path = "逆向き深度/plan.rs"]
mod plan;
#[path = "逆向き深度/run.rs"]
mod run;
#[path = "逆向き深度/深度画像def.rs"]
pub(crate) mod 深度画像def;
#[path = "逆向き深度/精度の反例.rs"]
pub(crate) mod 精度の反例;
#[path = "逆向き深度/重なりの反例.rs"]
pub(crate) mod 重なりの反例;

use std::process::ExitCode;

use blitz_file::絶対ファイルパス;

use crate::verify::検証の出力ルート;
use error::逆Z検収Error;
use plan::実行の別;

pub(crate) fn 反転深度を撮影して判定する(引数一覧: &[String]) -> ExitCode {
    let 出力ルート = 検証の出力ルート::fromリポジトリのルート();
    match try_検収する(&出力ルート, 引数一覧) {
        Ok(要約) => {
            println!("[xtask] reverse-depth成功: {要約}");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] reverse-depth失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn try_検収する(出力ルート: &検証の出力ルート, 引数一覧: &[String]) -> Result<String, 逆Z検収Error> {
    let 別 = plan::try_引数を読む(引数一覧)?;
    if 別 == 実行の別::計画を表示する {
        return Ok(plan::計画を表示する());
    }
    if !crate::ソースアセットの生成::検証用ソースアセットを生成して成否を返す() || !crate::アセットのコンパイル::地形世界を既定で生成する() {
        return Err(逆Z検収Error::検証用アセットを生成できなかった);
    }
    let 由来 = crate::リリースビルド::try_計測用に構築する("reverse-depth")?;
    let 置き場 = 出力ルート.置き場().逆向き深度の検収();
    let 出力先 = 置き場.このディレクトリ().clone();
    let 実行環境 = run::try_実行環境を作る(出力ルート, 出力先.clone())?;
    match 別 {
        実行の別::対照を採る => {
            run::try_対照を採る(&実行環境)?;
            try_由来を書く(置き場.対照の由来(), &由来, "standard-z far=10000")?;
            Ok(format!("標準Zの対照を{}へ保存した", 出力先))
        }
        実行の別::候補を比較する => {
            run::try_候補を採る(&実行環境)?;
            try_由来を書く(置き場.候補の由来(), &由来, "reverse-z far=10000")?;
            let 実景 = compare::try_対照と候補を比べる(出力ルート, &実行環境)?;
            let 精度 = 精度の反例::try_奥行き精度を反証する()?;
            let 重なり = 重なりの反例::try_前面色の保持を反証する()?;
            Ok(format!("{実景}、{精度}、{重なり}"))
        }
        実行の別::計画を表示する => Ok(plan::計画を表示する()),
    }
}

fn try_由来を書く(パス: &絶対ファイルパス, 由来: &crate::リリースビルド::構築の由来, 規約: &str) -> Result<(), 逆Z検収Error> {
    let mut 行一覧 = vec![format!("depth-contract={規約}")];
    行一覧.extend(由来.注記一覧());
    パス.try_一時ファイル経由で書き込む(行一覧.join("\n").as_bytes()).map_err(|誤り| 逆Z検収Error::由来を書けなかった { パス: パス.clone(), 誤り })
}
