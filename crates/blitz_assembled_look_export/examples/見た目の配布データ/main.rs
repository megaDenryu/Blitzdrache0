//! @contract @purpose インストーラーと試遊のビルド専用。出力は実行ファイルと並べるデータ1つだけで、プロジェクトには触れない。

use blitz_assembled_look_export::見た目のプレハブの書き出し;
use blitz_asset_compiler::ソースルート;
use blitz_chunk_editing_core::配布する見た目の一式;
use blitz_file::絶対ディレクトリパス;
use std::process::ExitCode;

fn main() -> ExitCode {
    match try_一式を書く() {
        Ok(()) => ExitCode::SUCCESS,
        Err(理由) => {
            eprintln!("[見た目の配布データ] {理由}");
            ExitCode::FAILURE
        }
    }
}

fn try_一式を書く() -> Result<(), Box<dyn std::error::Error>> {
    let 引数list: Vec<_> = std::env::args_os().skip(1).collect();
    let [出力, 材料] = 引数list.as_slice() else {
        return Err("配布データの出力先と、材料のソースルートが要る。".into());
    };
    let 配布先 = 絶対ディレクトリパス::try_from起動引数(出力)?;
    let ファイル = 配布する見た目の一式::ファイル(&配布先);
    let 材料 = ソースルート::ルートから組み立てる(絶対ディレクトリパス::try_from起動引数(材料)?);
    let 一式 = 見た目のプレハブの書き出し::try_配布データを組む(&材料)?;
    ファイル.try_親のディレクトリを作って一時ファイル経由で書き込む(&一式)?;
    // @contract @coupled 標準出力は xtask に返すファイル名1つだけ。位置の正本を読み手と分けない。
    eprintln!("[見た目の配布データ] {ファイル}: {} バイト", 一式.len());
    println!("{}", ファイル.名前の表記());
    Ok(())
}
