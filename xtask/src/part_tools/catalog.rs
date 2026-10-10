//! 部品のカタログを組み上げる入口。実体はアセットコンパイラの組み上げ器exampleであり、ここが担当するのは
//! 引数の受け渡しと終了コードの写しだけである。起こし方は`asset_generator`の器が持つ。
//!
//! `check-glb`と分けるのは、この検査がファイル1件では判定できないためである。対の相手がカタログに存在するかは、
//! 全件を読み終えて初めて答えが出る。
//! 参照: `_doc/設計/部品カタログと接合点.md`「カタログ横断の検査」

use std::process::ExitCode;

use crate::asset_generator::{アセット生成器の起動, 検査するファイルList, 生成の指定, 生成器の起動Error};

pub fn カタログを組み上げる(引数一覧: &[String]) -> ExitCode {
    match try_組み上げ器を走らせる(引数一覧) {
        Ok(()) => ExitCode::SUCCESS,
        Err(理由) => {
            eprintln!("[xtask] 部品カタログを組み上げられない: {理由}");
            eprintln!("使い方: cargo xtask part-catalog <部品のglbまたはgltfのパス> ...");
            ExitCode::FAILURE
        }
    }
}

fn try_組み上げ器を走らせる(引数一覧: &[String]) -> Result<(), 生成器の起動Error> {
    アセット生成器の起動::try_始める(&生成の指定::部品カタログを組み上げる {
        部品のファイル一覧: &検査するファイルList::try_fromコマンド行の語(引数一覧)?,
    })?
    .try_画面へ流したまま走らせて終わりを待つ()
}
