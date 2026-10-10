//! 遠方環境の更新を間引く区間の境界を跨ぐ瞬間に絵へ出る段差を、一日ぶん全部実測する入口。
//! 目視見本の庭を、境界を跨いだ時刻へ固定したまま、遠方環境を焼く太陽天頂区間だけ下側と上側へ
//! 差し替えた対の圧縮前HDRで撮り、固定領域(地面の拡散と粗さ水準別の球)ごとに差を集計する。
//!
//! 判定値を1つも持たないのは、上限の制定がこの実測を読んでから行われるためである(ヒストグラム範囲の制定と同じ様式)。
//! 機械が見るのは検証層の指摘0件・報告する値がすべて有限であること・代表点のA/B/A対照の3つである。
//!
//! 実時刻を境界の前後へ動かさないのは、直接光と空背景の連続変化が差へ混ざると間接照明の段差だけを測れなくなるためである。
//! 跨ぎの一覧は`--report-sun-zenith-crossings`が出す本番の導出から読む。
//! 参照: `_doc/設計/放射輝度問い合わせ階層.md`「間引きの実装設計」

mod control;
mod crossing;
mod difference;
mod error;
mod judgment;
mod measure;
mod picture;
mod record;
mod run;
mod scan;
mod summary;

use std::process::ExitCode;

use error::間引きの段差の計測Error;

use crate::acceptance::{アプリの起こし方, 描画検収の実行環境};

use crate::sample_world_region::try_固定領域一覧を作る;
use crate::verify::検証の出力ルート;

pub fn 遠方環境更新境界を実測する() -> ExitCode {
    match try_計測する(&検証の出力ルート::fromリポジトリのルート()) {
        Ok(要約) => {
            println!("[xtask] ibl-step成功: {要約}");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] ibl-step失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn try_計測する(出力ルート: &検証の出力ルート) -> Result<String, 間引きの段差の計測Error> {
    crate::visual_sample_world::try_目視見本世界を用意する(出力ルート).map_err(間引きの段差の計測Error::目視見本世界を用意できなかった)?;
    let 出力先 = 出力ルート.置き場().遠方環境の更新の段差の実測();
    let マスクの実行環境 = 描画検収の実行環境::try_new(
        アプリの起こし方::毎回cargoに構築させて起動する,
        crate::visual_sample_world::目視見本世界のアセットルートを作る(出力ルート),
        出力先.このディレクトリ().clone(),
    )?;
    let マスクの実行 = マスクの実行環境.try_描いて読み戻す(crate::sample_world_region::領域マスクの実行名, &crate::sample_world_region::領域マスクの起動指定を組み立てる())?;
    let 領域一覧 = try_固定領域一覧を作る(マスクの実行.画像())?;
    let 跨ぎ一覧 = crossing::try_一覧を読む()?;
    let 撮影の実行環境 = run::try_実行環境を作る(出力ルート, 出力先.このディレクトリ().clone())?;

    let 結果 = scan::try_走査する(&撮影の実行環境, &跨ぎ一覧, &領域一覧)?;
    judgment::check値が有限であること(&結果.集計一覧)?;
    record::try_生値を書く(出力先.生値(), &結果.生値)?;
    record::表を表示する(&結果.集計一覧, &跨ぎ一覧);
    let 対照の行 = judgment::try_対照を判定する(&撮影の実行環境, &跨ぎ一覧, &結果.集計一覧)?;
    let 絵の置き場 = picture::try_代表点の絵を書く(&撮影の実行環境, &跨ぎ一覧, &結果.集計一覧, &結果.地面の段差の降順)?;
    Ok(format!("{}。{対照の行}。代表点の絵は{}", record::要約を組む(&結果.集計一覧, &跨ぎ一覧, 出力先.このディレクトリ()), 絵の置き場.join("と")))
}
