//! @purpose @explain @see 乱数の種からクソゲー1本目のマップを作る入口。担当するのは種の文字列の受け取りと、ソースアセットの生成から
//! 実行時形式へ焼くまでの2工程を順に呼ぶことだけである。生成の中身はアセットコンパイラのexampleが持つ。
//!
//! 種を必須にするのは、既定の種を置くとその1つが暗黙の正本になり、種を変えた生成物と既定の生成物が
//! 同じ出力ルートで見分けられなくなるためである。生成器の起動そのものは`ソースの書き込み`が持つ。
//! 参照: `_doc/設計/ゲーム制作アーキテクチャ.md`「判断7: 地図の正本を持ち、生成は2系統に分ける」

#[path = "ゲームのマップの生成/error.rs"]
mod error;
#[path = "ゲームのマップの生成/ソースの書き込み.rs"]
pub mod ソースの書き込み;

use std::process::ExitCode;

use blitz_asset_compiler::マップ生成の乱数の種;

use crate::アセットのコンパイル;
use error::種の引数の解析Error;

/// @explain 種を導く選択肢の文字列。この文字列の直後の1語が種の値である。
const 種の選択肢の文字列: &str = "--seed";

pub fn クソゲー1本目の地図を生成する(引数一覧: &[String]) -> ExitCode {
    let 種 = match try_引数一覧から種を読む(引数一覧) {
        Ok(種) => 種,
        Err(理由) => {
            eprintln!("[xtask] gen-game-map失敗: {理由}");
            eprintln!("使い方: cargo xtask gen-game-map --seed <32ビットの非負整数>");
            return ExitCode::FAILURE;
        }
    };
    if 種からマップを生成する(種) { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// @explain ソースアセットを種から書き出し、続けて実行時形式へ焼く。焼く工程は既存のコンパイル入口をそのまま呼ぶ。
pub fn 種からマップを生成する(種: マップ生成の乱数の種) -> bool {
    match ソースの書き込み::try_write既定のソースルートの場所巡りの世界(種) {
        Ok(_) => アセットのコンパイル::場所巡り世界を既定で生成する(),
        Err(理由) => {
            eprintln!("[xtask] {理由}");
            false
        }
    }
}

fn try_引数一覧から種を読む(引数一覧: &[String]) -> Result<マップ生成の乱数の種, 種の引数の解析Error> {
    let [文字列, 値] = 引数一覧 else {
        return Err(種の引数の解析Error::引数が選択肢と値の2語でない);
    };
    if 文字列 != 種の選択肢の文字列 {
        return Err(種の引数の解析Error::知らない引数を渡された { 文字列: 文字列.clone() });
    }
    値.parse::<u32>()
        .map(マップ生成の乱数の種::new)
        .map_err(|誤り| 種の引数の解析Error::種を32ビットの非負整数として読めない { 文字列: 値.clone(), 誤り })
}
