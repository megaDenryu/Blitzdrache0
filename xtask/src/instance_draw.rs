//! OW4第1段の検収入口。植生インスタンス群が実際に描かれることを画素で、直接インスタンス描画になっていることを計数で確かめる。
//! 画素判定は4個体の世界、計数判定は4個体と64個体の2つの世界で行い、個体数を増やしてもGPU確保数が増えないことを比べる。
//! 個体が1体だけの対象が描画対象シェーダー定数の先頭を個体変換として読む経路は、恒等でないTRSを与えた1体の世界で別に見る。
//! この条件の中身は`single_instance`にある。
//! 参照: `_doc/設計/植生インスタンスと物量計測.md`「段階導入」

mod count_check;
mod error;
mod pixel_check;
mod single_instance;

use blitz_file::絶対ファイルパス;
use std::process::ExitCode;

use error::植生インスタンス描画の検収Error;

use crate::acceptance::{判定の名前, 描画フレーム数, 描画検収の実行環境, 検収の1回の実行, 検収の実行名, 検収シーン名};
use crate::vegetation_run;
use crate::verify::検証の出力ルート;

const 画素判定シーンの名前: &str = "vegetation_4";
const 計数判定シーンの名前: &str = "vegetation_64";
const 画素判定シーン: 検収シーン名 = 検収シーン名::new(画素判定シーンの名前);
const 計数判定シーン: 検収シーン名 = 検収シーン名::new(計数判定シーンの名前);
const 画素判定の個体数: u64 = 4;
const 計数判定の個体数: u64 = 64;
const フレーム数: 描画フレーム数 = 描画フレーム数::new(12);
const 起動引数: [&str; 4] = ["--unlit", "--no-post", "--report-draw-issue", "--report-memory"];

pub fn 植生インスタンスの描画を確認する() -> ExitCode {
    match try_検収する(&検証の出力ルート::fromリポジトリのルート()) {
        Ok(要約) => {
            println!("[xtask] instance-draw成功: {要約}");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] instance-draw失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

/// 実測を文字列へ入れないのは、この判定が数を型のまま両側へ置けるためである。何を比べたかは名前が言う。
const 個体数を増やした後のGPU確保数: 判定の名前 = 判定の名前::from定数("個体数を増やした後のGPU確保数(増やす前の実行と一致するはずである)");

fn try_検収する(出力ルート: &検証の出力ルート) -> Result<String, 植生インスタンス描画の検収Error> {
    if !crate::gen_source_assets::検証用ソースアセットを生成して成否を返す() || !crate::compile_assets::植生世界を既定で生成する() {
        return Err(植生インスタンス描画の検収Error::検証用アセットを生成できなかった);
    }
    let 実行環境 = vegetation_run::try_植生世界の実行環境を作る(出力ルート, 出力ルート.置き場().個体の描画の検収().このディレクトリ().clone())?;
    let シェーダー入口 = crate::shader_copy::try_一時コピーを作る(出力ルート.置き場().個体の描画の検収のシェーダー().このディレクトリ()).map_err(植生インスタンス描画の検収Error::シェーダーの一時コピーを作れなかった)?;

    let 少数 = try_一条件を描く(&実行環境, 画素判定シーン, 画素判定シーンの名前, &シェーダー入口)?;
    let 画素 = pixel_check::try_判定する(少数.画像())?;
    let 少数計数 = crate::report_parse::try_終了時報告から計数報告を取り出す(少数.報告())?;
    count_check::check計数(&少数計数, 画素判定の個体数)?;

    let 多数 = try_一条件を描く(&実行環境, 計数判定シーン, 計数判定シーンの名前, &シェーダー入口)?;
    let 多数計数 = crate::report_parse::try_終了時報告から計数報告を取り出す(多数.報告())?;
    count_check::check計数(&多数計数, 計数判定の個体数)?;
    個体数を増やした後のGPU確保数.try_一致を課す(多数計数.現在確保数, 少数計数.現在確保数)?;
    let 単一 = single_instance::try_検収する(&実行環境, &シェーダー入口)?;
    Ok(format!(
        "領域別非背景画素{:?}、シーン発行数1・距離区分別の発行数{:?}、個体数{画素判定の個体数}と{計数判定の個体数}、GPU確保数はどちらも{}、単一個体は{単一}",
        画素.領域別非背景画素数,
        多数計数.距離区分別のシャドウ.iter().map(|発行| 発行.発行数).collect::<Vec<u64>>(),
        少数計数.現在確保数
    ))
}

fn try_一条件を描く(
    実行環境: &描画検収の実行環境, シーン名: 検収シーン名, 実行名の文字列: &str, シェーダー入口: &絶対ファイルパス
) -> Result<検収の1回の実行, 植生インスタンス描画の検収Error> {
    let 実行 = 実行環境.try_描いて読み戻す(検収の実行名::try_new(実行名の文字列)?, &vegetation_run::植生世界の起動指定を組み立てる(シーン名, フレーム数, シェーダー入口, &起動引数))?;
    実行.報告().画面へ流す();
    Ok(実行)
}
