//! @explain @purpose @contract `building-prefabs` コマンド: 置ける建物と動物の見た目のプレハブを、ゲームと同じ組み立て規則で部品のモデルから組み、プロジェクトフォルダーの下の「素材/組んだ建物と動物」へ書く。
//!
//! 書き出しの本体は `blitz_assembled_look_export` の example `建物と動物の見た目の書き出し` にある。xtask は、`bake-project` と同じく、その example を子プロセスとして起動する。
//! xtask が、書き出しのクレートとその依存クレート(アセットコンパイラ・エディターの核)に依存しないようにするためである。
//! 子プロセスは、利用者の作業ディレクトリのまま起動する。相対パスの引数は、example が利用者の作業ディレクトリを基準に絶対パスへ変換する。
//! 引数に `--assets` が無ければ、xtask がリポジトリの `assets` のパスを補って渡す。材料のソースルートの場所の宣言を、xtask の1か所(`リポジトリのパス`)に保つためである。
//! エディターの実行ファイルの隣へ置く配布データは、別の入口 `見た目の配布データの組み立て` が組む。
//! 終了コードは、0 が成功、2 が引数の誤り、それ以外(組み立ての失敗・cargo のビルドの失敗・異常停止)は 1 にまとめる。

use std::process::{Command, ExitCode};

use crate::リポジトリのパス::リポジトリの中の木を組み立てる;

const 書き出しのクレート名: &str = "blitz_assembled_look_export";
const 書き出しのプログラム名: &str = "建物と動物の見た目の書き出し";

pub fn 建物と動物の見た目を書き出す(引数list: &[String]) -> ExitCode {
    let mut コマンド = Command::new("cargo");
    コマンド.args(["run", "-p", 書き出しのクレート名, "--example", 書き出しのプログラム名, "--"]).args(引数list);
    if !引数list.iter().any(|引数| 引数 == "--assets") {
        let 材料ディレクトリ = リポジトリの中の木を組み立てる().ソースアセットフォルダー().このディレクトリ().clone();
        コマンド.arg("--assets").arg(材料ディレクトリ.外部の道具へ渡すパス());
    }
    match コマンド.status() {
        Ok(終了状態) => match 終了状態.code() {
            Some(0) => ExitCode::SUCCESS,
            Some(2) => ExitCode::from(2),
            _ => ExitCode::FAILURE,
        },
        Err(エラー) => {
            eprintln!("[xtask] building-prefabs: {書き出しのクレート名} の example {書き出しのプログラム名} を起動できなかった: {エラー}");
            ExitCode::FAILURE
        }
    }
}
