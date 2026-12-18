//! @purpose `cargo xtask watch-assets`から呼ばれ、カタログのソース依存変更を再コンパイルする。

mod state;

use std::process::Command;
use std::thread;
use std::time::Duration;

use blitz_engine::実行時アセットのパス;
use blitz_file::絶対ディレクトリパス;

const 監視間隔: Duration = Duration::from_millis(250);

/// @contract 監視対象は板の世界のカタログである。地形世界を同時に見ないのは、1つの出力ルートが1つの世界しか持てないためである。
const 板の世界: &str = "chunk_world";

fn main() {
    if let Err(エラー) = try_実行する() {
        eprintln!("[watch_assets] {エラー}");
        std::process::exit(1);
    }
}

fn try_実行する() -> Result<(), String> {
    let 引数一覧: Vec<String> = std::env::args().skip(1).collect();
    let [ソース文字列, 出力文字列] = 引数一覧.as_slice() else {
        return Err("内部呼出しにはソースルートと出力ルートの2引数が必要である".to_string());
    };
    // @contract 前提: ソースルートと出力ルートは起動引数が名指す。絶対パスへ直すのはこの1回である。
    let ソース = 絶対ディレクトリパス::try_from起動引数(ソース文字列).map_err(|エラー| エラー.to_string())?;
    let 出力 = 実行時アセットのパス::ルートから組み立てる(絶対ディレクトリパス::try_from起動引数(出力文字列).map_err(|エラー| エラー.to_string())?);
    let mut 状態 = state::監視状態::try_読み込む(出力.カタログ())?;
    println!("[watch_assets] {}件のソース依存を監視", 状態.件数());
    loop {
        thread::sleep(監視間隔);
        if !状態.変更されたか() {
            continue;
        }
        println!("[watch_assets] ソース変更を検出したため再コンパイル");
        let 成功 = try_再コンパイルする(&ソース, 出力.このディレクトリ())?;
        状態 = state::監視状態::try_読み込む(出力.カタログ())?;
        if 成功 {
            println!("[watch_assets] 再コンパイル成功。{}件を監視", 状態.件数());
        }
    }
}

fn try_再コンパイルする(ソース: &絶対ディレクトリパス, 出力: &絶対ディレクトリパス) -> Result<bool, String> {
    let 状態 = Command::new("cargo")
        .args(["run", "-p", "blitz_asset_compiler", "--example", "アセットのコンパイル", "--"])
        .arg(ソース.外部の道具へ渡すパス())
        .arg(出力.外部の道具へ渡すパス())
        .arg(板の世界)
        .status()
        .map_err(|エラー| format!("cargoの起動に失敗した: {エラー}"))?;
    if !状態.success() {
        eprintln!("[watch_assets] 再コンパイル失敗。修正後の変更を待つ");
    }
    Ok(状態.success())
}
