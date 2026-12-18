//! @explain 地形LODのGPU継ぎ目検査。白い地形を番兵背景色へ描き、内側の継ぎ目に背景画素が露出しないことを全方向・段差・細粗入替で測る。

#[path = "lodのひび割れ/cases.rs"]
mod cases;
#[path = "lodのひび割れ/run.rs"]
mod run;
#[path = "lodのひび割れ/画像の確認.rs"]
mod 画像の確認;

use std::process::ExitCode;

use crate::acceptance::{描画検収の実行環境, 検収の実行名};
use crate::verify::コード健康診断の出力ルート;

pub fn 地形段差の継ぎ目を確認する() -> ExitCode {
    let 出力ルート = コード健康診断の出力ルート::fromリポジトリのルート();
    if !crate::ソースアセットの生成::検証用ソースアセットを生成して成否を返す() || !crate::アセットのコンパイル::地形世界を既定で生成する() {
        return ExitCode::FAILURE;
    }
    let 実行環境 = match run::try_実行環境を作る(&出力ルート, 出力ルート.出力先().地形の段差の継ぎ目の検収().このディレクトリ().clone()) {
        Ok(実行環境) => 実行環境,
        Err(誤り) => {
            eprintln!("[xtask] LOD継ぎ目検査の出力先を作れなかった: {誤り}");
            return ExitCode::FAILURE;
        }
    };
    let 条件一覧 = cases::全条件();
    let 総条件数 = 条件一覧.len();
    let mut 失敗数 = 0;
    let mut 総着目領域画素数 = 0_u64;
    for 条件 in 条件一覧 {
        let Some(画像) = 描いて報せる(&実行環境, &条件) else {
            失敗数 += 1;
            continue;
        };
        match 画像の確認::check継ぎ目(&画像, 条件.継ぎ目方向) {
            Ok(結果) => {
                総着目領域画素数 += 結果.着目領域画素数;
                println!("[xtask] LOD継ぎ目合格 {}: ROI {}画素、番兵背景0画素", 条件.名前, 結果.着目領域画素数);
            }
            Err(理由) => {
                eprintln!("[xtask] LOD継ぎ目不合格 {}: {理由}", 条件.名前);
                失敗数 += 1;
            }
        }
    }
    if 失敗数 == 0 {
        println!("[xtask] lod-crack成功: {総条件数}組合せ、ROI合計{総着目領域画素数}画素、番兵背景0画素");
        ExitCode::SUCCESS
    } else {
        eprintln!("[xtask] lod-crack失敗: {失敗数}組合せ");
        ExitCode::FAILURE
    }
}

/// @purpose @contract 1組を描いて絵を返す。描けなかったことを条件の名前つきで報せてから無しへ畳む。呼び出し元は無しを
/// 「この組は判定しない」と読むため、読めなかった理由を捨てると判定を飛ばしたのか合格したのかが出力から分からなくなる。
fn 描いて報せる(実行環境: &描画検収の実行環境, 条件: &cases::検査条件) -> Option<crate::acceptance::読み戻し画像> {
    let 実行名 = 検収の実行名::try_new(&条件.名前).map_err(|誤り| eprintln!("[xtask] {誤り}")).ok()?;
    match 実行環境.try_描いて読み戻す(実行名, &条件.to起動指定()) {
        Ok(実行) => Some(実行.画像を取り出す()),
        Err(誤り) => {
            eprintln!("[xtask] {}の描画か読み戻しに失敗した: {誤り}", 条件.名前);
            None
        }
    }
}
