//! エディターを動かす起動の工程。ログの書き手とフックを登録し、起動の引数を読んでエディターを開き、閉じられるまで待って、終了コードを返す。

use crate::エディターのウィンドウdef::{エディターの停止Error, 閉じた後の終わり方};
use crate::エディターの起動の仕方def::エディターの起動の仕方;
use crate::エディターの起動エラーdef::エディターの起動Error;
use crate::閉じられたときの扱いdef::閉じられたときの扱いKind;
use std::process::ExitCode;

pub(crate) fn エディターを起動して終了コードを返す() -> ExitCode {
    エディターを動かして終了コードを返す(std::env::args().skip(1))
}

fn エディターを動かして終了コードを返す(引数: impl Iterator<Item = String>) -> ExitCode {
    let ログ = crate::ログの書き手とフックの登録::ログの書き手を作ってフックと受け手を登録する();
    match エディターの起動の仕方::try_from起動の引数(引数) {
        Ok(仕方) => {
            ログ.起動を始める(仕方.ログの起動の種類());
            let 扱い = 仕方.閉じられたときの扱い();
            print終了の結果(crate::エディターの実行::try_エディターを開いて閉じられるまで待つ(仕方), 扱い)
        }
        Err(エラー) => print失敗の終了コード(エディターの起動Error::from(エラー).into()),
    }
}

fn print終了の結果(結果: Result<閉じた後の終わり方, エディターの停止Error>, 閉じられたときの扱い: 閉じられたときの扱いKind) -> ExitCode {
    match 結果 {
        Ok(閉じた後の終わり方::閉じられた) => 閉じられたときの扱い.to閉じられたときの終了コード(),
        Ok(閉じた後の終わり方::別のエディターを前に出して終わった) => ExitCode::SUCCESS,
        // 検証層の指摘の件数は、エディターとレンダラーを破棄した後に読む。破棄のときの指摘も数えるためである。
        Ok(閉じた後の終わり方::決まった回数を描き終えた(結果, カウンタ)) => {
            let 件数 = カウンタ.指摘件数();
            結果.報告の行(件数).iter().for_each(|行| println!("{行}"));
            if 結果.合格したか(件数) { ExitCode::SUCCESS } else { ExitCode::FAILURE }
        }
        Err(エラー) => print失敗の終了コード(エラー),
    }
}

fn print失敗の終了コード(エラー: エディターの停止Error) -> ExitCode {
    log::error!("[blitz_editor] {エラー}");
    ExitCode::FAILURE
}
