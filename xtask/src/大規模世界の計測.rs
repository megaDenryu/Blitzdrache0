//! 8km×10km世界をkm級の固定経路で走らせ、OW4と同じ計器を採る入口。

#[path = "大規模世界の計測/arguments.rs"]
mod arguments;
#[path = "大規模世界の計測/launch.rs"]
pub(crate) mod launch;

use std::process::ExitCode;

pub(crate) use arguments::大規模世界の計測指定;

pub(crate) fn 大規模世界の固定経路を計測する(引数一覧: &[String]) -> ExitCode {
    let 指定 = match arguments::try_引数を読む(引数一覧) {
        Ok(指定) => 指定,
        Err(理由) => {
            eprintln!("[xtask] large-world-benchの引数が不正: {理由}");
            return ExitCode::FAILURE;
        }
    };
    if 指定.計画だけを表示するか {
        let リポジトリ = crate::リポジトリのパス::リポジトリの中の木を組み立てる();
        let シェーダー = crate::シェーダーの複写::シェーダーの一時コピーのパス::ルートから組み立てる(リポジトリ.シェーダーの置き場().このディレクトリ().clone());
        let 引数 = launch::起動引数を作る(&指定, シェーダー.入口());
        println!("[xtask] large-world-bench計画: {}", 引数.join(" "));
        return ExitCode::SUCCESS;
    }
    match crate::ow4_bench::try_大規模世界を測る(&指定) {
        Ok(()) => {
            println!("[xtask] large-world-bench成功: 検証層の指摘0件、3回の計測完了");
            ExitCode::SUCCESS
        }
        Err(理由) => {
            eprintln!("[xtask] large-world-bench失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}
