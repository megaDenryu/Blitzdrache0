//! @explain @purpose @see 順3-Ibの検収入口。与えた遠方環境の上に拡散照度・鏡面畳込み・反射率積分表を検証層を有効にした
//! ウインドウなし実行のGPUで焼いて読み戻し、定数環境の解析解との一致・全テクセルの健全性・粗さを上げたときの
//! ばらつきの単調な減り・最詳細段が遠方環境の複製であること・面境界の連続性・代表テクセルのCPU正本との一致を判定する。
//!
//! 遠方環境の検収と別のコマンドにするのは、判定の関心事が違うためである。あちらは天空放射輝度供給から焼いた1枚が
//! 大気の数学と一致するかを見るのに対し、こちらは与えた環境と畳み込みの結果の関係だけを見て、大気を1つも使わない。
//! 1つのコマンドへ混ぜると、大気の欠陥と畳み込みの欠陥が同じ失敗として出る。
//! 参照: `_doc/設計/放射輝度問い合わせ階層.md`「検収(機械判定)」

#[path = "派生した環境/judgment.rs"]
mod judgment;
#[path = "派生した環境/parse.rs"]
mod parse;
#[path = "派生した環境/rows.rs"]
mod rows;
#[path = "派生した環境/thresholds.rs"]
mod thresholds;

use std::process::ExitCode;

use crate::acceptance::{アプリの起こし方, 世界を読まずに報告を採る実行環境, 検収Error, 検収の実行名, 終了時報告};

/// @purpose この実行を指す名前。絵は書き出さないが、失敗の文面がどの実行かを名指すために要る。
const 派生表現の実行名: 検収の実行名 = 検収の実行名::from定数("derived_environment");

pub fn 派生表現の生成を確認する() -> ExitCode {
    match try_検収する() {
        Ok(要約) => {
            println!("[xtask] derived-environment成功: {要約}");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] derived-environment失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn try_検収する() -> Result<String, 検収Error> {
    let 出力 = try_報告を採る()?;
    let 報告 = parse::try_報告を取り出す(&出力).inspect_err(|_| 出力.標準エラーを画面へ流す())?;
    let 判定 = judgment::check全項目(&報告).inspect_err(|_| 出力.標準エラーを画面へ流す())?;
    print派生表現の読み戻しの表(&報告);
    Ok(判定.to要約(&報告))
}

/// @explain 判定の根拠になった数を人が読める形で並べる。判定そのものは`judgment`が済ませている。
fn print派生表現の読み戻しの表(報告: &rows::報告) {
    println!("派生表現の読み戻し:");
    for 行 in &報告.統計 {
        println!("  {}: テクセル数{} (非有限{} 負{} 予約が非零{})", 行.種別, 行.テクセル数, 行.非有限, 行.負, 行.予約が非零);
    }
    for 行 in &報告.分散 {
        println!("  鏡面段{}のばらつき: {:.3e}", 行.段, 行.分散);
    }
    for 行 in &報告.面境界 {
        println!("  面境界({} 段{} 一辺{}): 稜線{}本 最大相対差{:.3e}", 行.種別, 行.段, 行.一辺, 行.稜線数, 行.最大相対差);
    }
}

/// @explain @purpose 派生表現を焼かせて報告を採る。検証層の指摘は判定の一部としてこの入口が読むため、
/// 実行環境が零件を確かめる口は通さない。
fn try_報告を採る() -> Result<終了時報告, 検収Error> {
    println!("[xtask] blitz_appの派生表現報告を実行");
    let 実行環境 = 世界を読まずに報告を採る実行環境::new(アプリの起こし方::毎回cargoに構築させて起動する);
    実行環境.try_報告を採る(派生表現の実行名, &["--report-derived-environment"])
}
