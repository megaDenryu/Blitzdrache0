//! @purpose @explain @see OW2のDoD計測入口。固定経路を自動移動させ、予算を十分に取った条件と縮退させる条件の2つでチャンクの読込・解除を測る。
//! 条件AはRAM・VRAMの推移を採って表示し、増えていないかは人が読む。条件Bは縮退が起きたことと、縮退の順序が再現することを確かめる。
//! 縮退を起こさない上限と起こす上限は同時に置けないため、条件を分けて順に実行する。
//! 参照: `_doc/設計/チャンクストリーミング.md`「固定経路の自動移動」

#[path = "ストリーミングの計測/condition_a.rs"]
mod condition_a;
#[path = "ストリーミングの計測/condition_b.rs"]
mod condition_b;
#[path = "ストリーミングの計測/事象の順序.rs"]
mod 事象の順序;
#[path = "ストリーミングの計測/順序の比較.rs"]
pub(crate) mod 順序の比較;

use crate::verify::コード健康診断の出力ルート;
use std::process::ExitCode;

const 既定条件Aフレーム数: &str = "3600";

pub fn ストリーミング経路の資源を計測する(引数一覧: &[String]) -> ExitCode {
    let 出力ルート = コード健康診断の出力ルート::fromリポジトリのルート();
    let フレーム数 = match 引数一覧 {
        [] => 既定条件Aフレーム数.to_string(),
        [フレーム数] if フレーム数.parse::<u32>().is_ok() => フレーム数.clone(),
        _ => {
            eprintln!("使い方: cargo xtask streaming-bench [条件Aのフレーム数]");
            return ExitCode::FAILURE;
        }
    };
    if !crate::ソースアセットの生成::検証用ソースアセットを生成して成否を返す() || !crate::アセットのコンパイル::既定を生成する() {
        return ExitCode::FAILURE;
    }
    if !condition_a::固定経路を反復実行しながら資源を採取する(&出力ルート, &フレーム数) {
        eprintln!("[xtask] streaming-bench失敗: 条件A(予算を十分に取った反復)");
        return ExitCode::FAILURE;
    }
    if !condition_b::固定経路を二回実行して読込解除順を突き合わせる(&出力ルート) {
        eprintln!("[xtask] streaming-bench失敗: 条件B(縮退させた順序の再現)");
        return ExitCode::FAILURE;
    }
    println!("[xtask] streaming-bench成功");
    ExitCode::SUCCESS
}
