//! @explain カタログの依存ファイルを監視し、変更時に実行時アセットを再生成する入口。
//! 監視器の起こし方は`アセット生成器`の器が持つ。

use blitz_asset_compiler::{ソースルート, 実行時形式の出力ルート};
use blitz_file::絶対ディレクトリパス;

use std::process::ExitCode;

use crate::verify::コード健康診断の出力ルート;
use crate::アセット生成器::{アセット生成器の起動, 生成の指定, 生成器の起動Error};

pub fn アセットを監視して再生成する(引数一覧: &[String]) -> ExitCode {
    let (ソース, 出力) = match 引数一覧 {
        [] => (
            crate::アセットのコンパイル::リポジトリのソースルート(),
            コード健康診断の出力ルート::default().出力先().板の世界の実行時形式().このディレクトリ().clone(),
        ),
        [ソース, 出力] => match (絶対ディレクトリパス::try_from起動引数(ソース), 絶対ディレクトリパス::try_from起動引数(出力)) {
            (Ok(ソース), Ok(出力)) => (ソースルート::ルートから組み立てる(ソース), 出力),
            (Err(理由), _) | (_, Err(理由)) => {
                eprintln!("[xtask] ソースルートか出力ルートを絶対パスにできない: {理由}");
                return ExitCode::FAILURE;
            }
        },
        _ => {
            eprintln!("使い方: cargo xtask watch-assets [ソースルート 出力ルート]");
            return ExitCode::FAILURE;
        }
    };
    if !crate::アセットのコンパイル::実行時形式を生成する(&ソース, &出力, crate::アセット生成器::世界名::板の世界) {
        return ExitCode::FAILURE;
    }
    println!("[xtask] アセット監視を開始。終了はCtrl+C");
    match try_監視器を走らせる(&ソース, 出力) {
        Ok(()) => ExitCode::SUCCESS,
        Err(理由) => {
            eprintln!("[xtask] アセット監視が終わった: {理由}");
            ExitCode::FAILURE
        }
    }
}

/// @purpose 出力ディレクトリを作るのは監視器の側であり、包むだけのこの構築は失敗も副作用も持たない。
fn try_監視器を走らせる(ソースルート: &ソースルート, 出力先: 絶対ディレクトリパス) -> Result<(), 生成器の起動Error> {
    アセット生成器の起動::try_始める(&生成の指定::アセットの変更を見張る {
        ソースルート,
        出力ルート: &実行時形式の出力ルート::ディレクトリを作らずに指す(出力先),
    })?
    .try_画面へ流したまま走らせて終わりを待つ()
}
