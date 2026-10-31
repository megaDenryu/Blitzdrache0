//! エンジンの共有DLLへ、エディターと同じアプリのアイコンを同じ番号の Windows のリソースとして埋め込むビルドスクリプト。
//!
//! 開発中のビルドでは winit が共有DLLに入る。winit の `Icon::from_resource` は、winit が入ったモジュールの像の先頭(`__ImageBase`)からリソースを探すため、エディターの実行ファイルにだけ埋め込むとアイコンが見つからない。
//! 埋め込む手順・番号・アイコンのファイルのパスの宣言は、エディターのビルドスクリプトと同じ1つのファイルを `#[path]` で取り込み、写しを持たない。
//! 参照: `_doc/設計/試遊のホストの部品の実装の設計.md` の3.4

#[path = "../blitz_editor/src/アイコンのリソースの番号の定義.rs"]
mod アイコンのリソースの番号の定義;
#[path = "../blitz_editor/src/アイコンの埋め込みの手順.rs"]
mod アイコンの埋め込みの手順;

use std::process::ExitCode;

// mainがResultを返すとCargoには誤りのDebug形式だけが出るため、誤りはDisplay形式で標準エラー出力へ書き、失敗の終了コードで終える。
fn main() -> ExitCode {
    match アイコンの埋め込みの手順::try_対象がwindowsならアイコンを埋め込む() {
        Ok(()) => ExitCode::SUCCESS,
        Err(誤り) => {
            eprintln!("{誤り}");
            ExitCode::FAILURE
        }
    }
}
