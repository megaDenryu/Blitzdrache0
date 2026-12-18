//! @explain @purpose @external 裏の子プロセスとは、段の子プロセスを別のスレッドで走らせ、標準出力と標準エラーを端末にもログにも流さず子の中へ溜めておく走り方のことである。
//! 溜めた出力は、段の順番が来たときに `端末とログの両方へ流す出力係::try_溜めた出力を流す` が流す。ログに出る行の順番を段の順のまま保つためである。
//! 標準出力と標準エラーを両方読み切る `Command::output` に任せるのは、片方の管が満杯になって子が止まるのを標準ライブラリが防ぐためである。
//! 時間は、起動した時点から、子が終わった時点(待ち手のスレッドが `output` から戻った時点)までを測る。順番が来て待ち始めた時点は含めない。

use std::process::{Command, Output};
use std::thread::JoinHandle;

use super::コード健康診断の実行error::コード健康診断の実行Error;
use super::工程の時間def::{工程の時間, 計測の始まり, 計測の終わり};

pub struct 裏の子プロセス {
    始まり: 計測の始まり,
    待ち手: JoinHandle<(std::io::Result<Output>, 計測の終わり)>,
}

impl 裏の子プロセス {
    pub fn 起動する(mut 命令: Command) -> Self {
        let 始まり = 計測の始まり::fromいま();
        Self {
            始まり,
            待ち手: std::thread::spawn(move || {
                let 結果 = 命令.output();
                (結果, 計測の終わり::fromいま())
            }),
        }
    }

    pub fn try_終わりを待つ(self) -> Result<(Output, 工程の時間), コード健康診断の実行Error> {
        let Self { 始まり, 待ち手 } = self;
        let (結果, 終わり) = 待ち手.join().unwrap_or_else(|_| (Err(std::io::Error::other("裏の子プロセスを待つスレッドが落ちた")), 計測の終わり::fromいま()));
        let 出力 = 結果.map_err(コード健康診断の実行Error::段の子プロセスを起動できなかった)?;
        Ok((出力, 始まり.終わりまでの時間(終わり)))
    }
}
