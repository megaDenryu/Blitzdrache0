//! 起動の引数の先頭の語で、エディターを動かす起動かDLLの確認かへ振り分け、終了コードを返す工程。

use crate::エディターのウィンドウdef::{エディターの停止Error, 閉じた後の終わり方};
use crate::エディターの起動の仕方def::エディターの起動の仕方;
use crate::エディターの起動エラーdef::エディターの起動Error;
use crate::起動の振り分けkinddef::起動の振り分けKind;
use std::process::ExitCode;

pub(crate) fn エディターを起動して終了コードを返す() -> ExitCode {
    let mut 引数 = std::env::args().skip(1).peekable();
    match エディターの起動の仕方::振り分け先を判定する(引数.peek().map(String::as_str)) {
        // 確認はログの書き手もフックも登録しない。確認の途中のログを、起動の種類が決まる前の「起動の失敗」のファイルへ書かないためである。
        #[cfg(feature = "試遊")]
        起動の振り分けKind::試遊の読み込みを確認する => {
            引数.next();
            crate::試遊の読み込みの確認::print確認の結果(引数)
        }
        起動の振り分けKind::エディターを動かす => エディターを動かして終了コードを返す(引数),
    }
}

fn エディターを動かして終了コードを返す(引数: impl Iterator<Item = String>) -> ExitCode {
    let ログ = crate::ログの書き手とフックの登録::ログの書き手を作ってフックと受け手を登録する();
    let 結果 = match エディターの起動の仕方::try_from起動の引数(引数) {
        Ok(仕方) => {
            ログ.起動を始める(仕方.ログの起動の種類());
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
