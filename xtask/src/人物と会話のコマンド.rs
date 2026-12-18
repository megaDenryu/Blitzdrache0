//! @explain @coupled @contract `check-people`・`judge-scenes`・`scene-table`・`list-dialogue` コマンド: プロジェクトフォルダーの人物のフォルダーと進行の定義を、GUI なしで検査し、場面を判定し、章と時間帯ごとの場面の表を出し、台詞の識別子を一覧する。
//!
//! 本体は `blitz_person_editing_core` の example `人物と会話のコマンド` にある。xtask は、`bake-project` と同じく、その example を子プロセスとして起動する。
//! xtask が、人物定義の核とその依存クレートに依存しないようにするためである。
//! 子プロセスは、利用者の作業ディレクトリのまま起動する。相対パスの引数は、example が利用者の作業ディレクトリを基準に絶対パスへ変換する。
//! 終了コードは、0 が成功、2 が引数の誤り、それ以外(検査の問題・判定できない・読めない・cargo のビルドの失敗・異常停止)は 1 にまとめる。

use std::process::{Command, ExitCode};

const 人物定義の核のクレート名: &str = "blitz_person_editing_core";
const プログラム名: &str = "人物と会話のコマンド";

/// @explain @contract この関数は、コマンド名(`check-people` など)と引数を、example へそのまま渡して実行し、終了コードを 0・1・2 へ写す。
pub fn 人物と会話のコマンドを実行する(コマンド名: &str, 引数list: &[String]) -> ExitCode {
    let mut コマンド = Command::new("cargo");
    コマンド.args(["run", "-p", 人物定義の核のクレート名, "--example", プログラム名, "--", コマンド名]).args(引数list);
    match コマンド.status() {
        Ok(終了状態) => match 終了状態.code() {
            Some(0) => ExitCode::SUCCESS,
            Some(2) => ExitCode::from(2),
            _ => ExitCode::FAILURE,
        },
        Err(エラー) => {
            eprintln!("[xtask] {コマンド名}: {人物定義の核のクレート名} の example {プログラム名} を起動できなかった: {エラー}");
            ExitCode::FAILURE
        }
    }
}
