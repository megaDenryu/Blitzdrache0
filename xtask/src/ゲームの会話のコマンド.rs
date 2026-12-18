//! @explain @contract `judge-scenes-in-game` コマンド: ベイクした実行時アセットの台本を、ゲームの中で話しかけるときと同じ町の会話のメソッドで選び、人物ごとの判定と1回目と2回目に出る会話を GUI なしで出す。
//!
//! 本体は `blitz_game_rules` の example `ゲームの会話のコマンド` にある。xtask は、`judge-scenes` と同じく、その example を子プロセスとして起動する。
//! xtask が、ゲームの規則とその依存クレートに依存しないようにするためである。
//! 子プロセスは、利用者の作業ディレクトリのまま起動する。相対パスの引数は、example が利用者の作業ディレクトリを基準に絶対パスへ変換する。
//! 終了コードは、0 が成功、2 が引数の誤り、それ以外(アセットの読み込み失敗・指定した章か時間帯の名前が無い・cargo のビルドの失敗・異常停止)は 1 にまとめる。

use std::process::{Command, ExitCode};

const ゲームの規則のクレート名: &str = "blitz_game_rules";
const プログラム名: &str = "ゲームの会話のコマンド";

/// @explain 引数を example へそのまま渡して実行し、終了コードを 0・1・2 へ変換して返す。
pub fn ゲームの会話のコマンドを実行する(引数list: &[String]) -> ExitCode {
    let mut コマンド = Command::new("cargo");
    コマンド.args(["run", "-p", ゲームの規則のクレート名, "--example", プログラム名, "--"]).args(引数list);
    match コマンド.status() {
        Ok(終了状態) => match 終了状態.code() {
            Some(0) => ExitCode::SUCCESS,
            Some(2) => ExitCode::from(2),
            _ => ExitCode::FAILURE,
        },
        Err(エラー) => {
            eprintln!("[xtask] judge-scenes-in-game: {ゲームの規則のクレート名} の example {プログラム名} を起動できなかった: {エラー}");
            ExitCode::FAILURE
        }
    }
}
