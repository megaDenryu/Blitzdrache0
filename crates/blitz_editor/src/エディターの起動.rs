//! 起動の仕方を1回読み、画面を使う起動かDLLの確認かへ振り分け、終了コードを返す工程。

use crate::エディターのウィンドウdef::{エディターの停止Error, 閉じた後の終わり方};
use crate::エディターの起動の仕方def::エディターの起動の仕方;
use crate::エディターの起動エラーdef::エディターの起動Error;
use std::process::ExitCode;

pub(crate) fn エディターを起動して終了コードを返す() -> ExitCode {
    let ログ = crate::ログの書き手とフックの登録::ログの書き手を作ってフックと受け手を登録する();
    let 起動 = エディターの起動の仕方::try_from起動の引数(std::env::args().skip(1));
    let 結果 = match 起動 {
        #[cfg(feature = "試遊")]
        Ok(エディターの起動の仕方::試遊の読み込みを確認する) => return crate::試遊の読み込みの確認::print確認の結果(),
        #[cfg(feature = "試遊")]
        Err(エラー @ crate::起動の指定def::起動の指定の読み込みError::試遊の読み込みの確認の余分な引数(_)) => {
            return crate::試遊の読み込みの確認::print引数のエラー(&エラー);
        }
        Ok(仕方) => {
            if let Some(種類) = 仕方.ログの起動の種類() {
                ログ.起動を始める(種類);
            }
            crate::エディターの実行::try_エディターを開いて閉じられるまで待つ(仕方)
        }
        Err(エラー) => Err(エディターの起動Error::from(エラー).into()),
    };
    print終了の結果(結果)
}

fn print終了の結果(結果: Result<閉じた後の終わり方, エディターの停止Error>) -> ExitCode {
    match 結果 {
        Ok(閉じた後の終わり方::閉じられた) => ExitCode::SUCCESS,
        // 検証層の指摘の件数は、エディターとレンダラーを破棄した後に読む。破棄のときの指摘も数えるためである。
        Ok(閉じた後の終わり方::決まった回数を描き終えた(結果, カウンタ)) => {
            let 件数 = カウンタ.指摘件数();
            結果.報告の行(件数).iter().for_each(|行| println!("{行}"));
            if 結果.合格したか(件数) { ExitCode::SUCCESS } else { ExitCode::FAILURE }
        }
        Err(エラー) => {
            log::error!("[blitz_editor] {エラー}");
            ExitCode::FAILURE
        }
    }
}
