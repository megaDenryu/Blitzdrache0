//! 起こしたエディター: 画面なしの起動で起こしたエディターの子プロセス。標準出力から配信の URL の行を読み、標準入力を閉じて終わらせる。
//!
//! エディターを cargo に組ませ(`editor-smoke` と同じ組み方)、組んだ実行ファイルを `cargo run` を通さず直接起こす。先に `cargo build` だけを走らせるのは、組む長い時間と、エディターが配信の URL を出すまでの時間を分け、後者にだけ待つ上限を置くためである。
//! 直接起こすのは、時間切れで止めるときに `kill` が実行ファイルそのものへ届くようにするためである。`cargo run` を挟むと `kill` が cargo にしか届かず、Windows ではエディターが親を失って残り、ポートと実行ファイルを掴み続ける。
//! 実行ファイルは、xtask 自身の実行ファイルの置き場(エディターも同じ出力の木の同じ場所に置かれる)から導く。
//! エディターの標準出力は読み手のスレッドが最後まで読み続ける。読まないとパイプが詰まり、エディターが止まるためである。

use std::io::{BufRead, BufReader};
use std::net::SocketAddr;
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use blitz_file::{ファイル名, 相対ディレクトリパス, 絶対ディレクトリパス, 絶対ファイルパス};

use super::確認の失敗def::確認の失敗;
use crate::インストーラーの組み立て::エディターの実行ファイルのクレート;

/// エディターへ渡す、画面なしの起動を選ぶ引数。エディターの起動の仕方(`crates/blitz_editor/src/エディターの起動の仕方def.rs` の `画面なしの語`)と同じ語である。
const 画面なしの引数: &str = "--headless";
/// エディターが標準出力へ出す、配信の URL の行の前置き。エディターの画面なしの起動(`crates/blitz_editor/src/画面なしの起動def.rs` の `配信のURLの行の前置き`)と同じ前置きである。
const 配信のURLの行の前置き: &str = "[blitz_editor] 配信のURL ";
/// ビルドの後に起こしたエディターが、配信の URL の行を出すまで待つ上限。
const 配信のURLを待つ時間: Duration = Duration::from_secs(60);
/// 標準入力を閉じた後に、エディターが終わるまで待つ上限。
const 終わりを待つ時間: Duration = Duration::from_secs(30);
const 終わりを見る間隔: Duration = Duration::from_millis(50);

/// 起こしたエディターとは、標準入力と標準出力を握って起こした、画面なしのエディターの子プロセスのことである。捨てると、まだ終わっていなければ止める。
pub(super) struct 起こしたエディター {
    子: Child,
    標準入力: Option<ChildStdin>,
    標準出力の行: mpsc::Receiver<String>,
}

/// エディターをデバッグ版で組む。検証層がデバッグ版だけで有効になるため、`editor-smoke` と同じくデバッグ版である。
pub(super) fn try_エディターを組む(リポジトリ: &絶対ディレクトリパス) -> Result<(), 確認の失敗> {
    println!("> cargo build --package {}", エディターの実行ファイルのクレート::クレート名());
    let 状態 = Command::new("cargo")
        .current_dir(リポジトリ.外部の道具へ渡すパス())
        .args(["build", "--package"])
        .arg(エディターの実行ファイルのクレート::クレート名())
        .status()
        .map_err(確認の失敗::cargoを起こせない)?;
    if 状態.success() { Ok(()) } else { Err(確認の失敗::ビルドが失敗した(状態)) }
}

// 組んだエディターの実行ファイルのパスを、xtask 自身の実行ファイルの置き場から導く。
fn try_実行ファイルのパスを求める() -> Result<絶対ファイルパス, 確認の失敗> {
    let 決められない = |事由: String| 確認の失敗::実行ファイルの置き場を決められない(事由);
    let 置き場 = 絶対ディレクトリパス::try_実行ファイル置き場().map_err(|理由| 決められない(理由.to_string()))?;
    let 名前 = ファイル名::try_new(format!("{}{}", エディターの実行ファイルのクレート::クレート名(), std::env::consts::EXE_SUFFIX)).map_err(|理由| 決められない(理由.to_string()))?;
    Ok(置き場.相対ファイルパスを繋ぐ(&相対ディレクトリパス::根().ファイル(名前)))
}

impl 起こしたエディター {
    /// 組んだエディターの実行ファイルを、プロジェクト置き場を渡して画面なしで直接起こす。番号は渡さず、ランダムに任せる。
    pub(super) fn try_起こす(置き場: &絶対ディレクトリパス) -> Result<Self, 確認の失敗> {
        let 実行ファイル = try_実行ファイルのパスを求める()?;
        println!("> {} {画面なしの引数} {置き場}", 実行ファイル.外部の道具へ渡すパス().display());
        let mut 子 = Command::new(実行ファイル.外部の道具へ渡すパス())
            .arg(画面なしの引数)
            .arg(置き場.外部の道具へ渡すパス())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(確認の失敗::エディターを起こせない)?;
        let 標準入力 = 子.stdin.take();
        let 標準出力 = 子.stdout.take().map(BufReader::new);
        let (送信側, 標準出力の行) = mpsc::channel();
        thread::spawn(move || {
            let Some(読み手) = 標準出力 else { return };
            for 行 in 読み手.lines().map_while(Result::ok) {
                let _ = 送信側.send(行);
            }
        });
        Ok(Self { 子, 標準入力, 標準出力の行 })
    }

    /// 配信の URL の行が出るのを、上限まで待って、接続先を返す。
    pub(super) fn try_接続先を待つ(&self) -> Result<SocketAddr, 確認の失敗> {
        let 期限 = Instant::now() + 配信のURLを待つ時間;
        loop {
            let 残り = 期限.saturating_duration_since(Instant::now());
            match self.標準出力の行.recv_timeout(残り) {
                Ok(行) => {
                    if let Some(表記) = 行.strip_prefix(配信のURLの行の前置き) {
                        return 接続先を読む(表記);
                    }
                }
                Err(RecvTimeoutError::Timeout) => return Err(確認の失敗::エディターが配信のURLを出さなかった(format!("{配信のURLを待つ時間:?}待っても出なかった"))),
                Err(RecvTimeoutError::Disconnected) => return Err(確認の失敗::エディターが配信のURLを出さなかった("行を出す前に標準出力が閉じた(エディターが終わった)".to_string())),
            }
        }
    }

    /// 標準入力を閉じ、エディターが終わるのを待って、終わり方を返す。上限までに終わらなければ止めて失敗を返す。
    pub(super) fn try_標準入力を閉じて終わりを待つ(mut self) -> Result<ExitStatus, 確認の失敗> {
        drop(self.標準入力.take());
        let 期限 = Instant::now() + 終わりを待つ時間;
        while Instant::now() < 期限 {
            match self.子.try_wait() {
                Ok(Some(状態)) => return Ok(状態),
                Ok(None) => thread::sleep(終わりを見る間隔),
                Err(理由) => return Err(確認の失敗::エディターが正しく終わらなかった(format!("終わりを確かめられなかった: {理由}"))),
            }
        }
        let _ = self.子.kill();
        let _ = self.子.wait();
        Err(確認の失敗::エディターが正しく終わらなかった(format!("標準入力を閉じて{終わりを待つ時間:?}待っても終わらなかったため、止めた")))
    }
}

impl Drop for 起こしたエディター {
    // 終わりを待つ処理を通らずに捨てられた(筋書きの途中の失敗)ときに、終わっていなければ止める。
    fn drop(&mut self) {
        drop(self.標準入力.take());
        if matches!(self.子.try_wait(), Ok(None)) {
            let _ = self.子.kill();
            let _ = self.子.wait();
        }
    }
}

// 配信の URL(`http://127.0.0.1:番号/`)の表記から、接続先のソケットアドレスを読む。
fn 接続先を読む(配信のURLの表記: &str) -> Result<SocketAddr, 確認の失敗> {
    let アドレス部 = 配信のURLの表記.trim().strip_prefix("http://").map(|残り| 残り.trim_end_matches('/'));
    アドレス部
        .and_then(|表記| 表記.parse::<SocketAddr>().ok())
        .ok_or_else(|| 確認の失敗::エディターが配信のURLを出さなかった(format!("配信の URL として読めない: {配信のURLの表記}")))
}
