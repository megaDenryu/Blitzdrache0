//! 裏の子プロセスとは、段の子プロセスを別のスレッドで走らせ、標準出力と標準エラーを端末にもログにも流さず子の中へ溜めておく走り方のことである。
//! 溜めた出力は、段の順番が来たときに `端末とログの両方へ流す出力係::try_溜めた出力を流す` が流す。ログに出る行の順番を段の順のまま保つためである。
//! 標準出力と標準エラーを両方読み切る `Command::output` に任せるのは、片方の管が満杯になって子が止まるのを標準ライブラリが防ぐためである。

use std::process::{Command, Output};
use std::thread::JoinHandle;

use super::コード健康診断の実行error::コード健康診断の実行Error;

pub struct 裏の子プロセス {
    待ち手: JoinHandle<std::io::Result<Output>>,
}

impl 裏の子プロセス {
    pub fn 起動する(mut 命令: Command) -> Self {
        Self {
            待ち手: std::thread::spawn(move || 命令.output()),
        }
    }

    /// 子が終わるまで待ち、溜めた出力と終了状態を返す。
    pub fn try_終わりを待つ(self) -> Result<Output, コード健康診断の実行Error> {
        self.待ち手
            .join()
            .unwrap_or(Err(std::io::Error::other("裏の子プロセスを待つスレッドが落ちた")))
            .map_err(コード健康診断の実行Error::段の子プロセスを起動できなかった)
    }
}
