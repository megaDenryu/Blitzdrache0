//! コマンドの指定を実行する。実行時アセットから名簿と台本の組を読み、判定の結果を作って出す。判定・会話の選び方・時点と話した回数の扱いは、公開の関数とメソッドが持ち、ここは呼ぶだけである。

use std::process::ExitCode;

use crate::コマンドの指定::コマンドの指定;
use crate::出力::{print失敗, print結果};
use crate::判定の結果::判定の結果;
use crate::読み込み::try_read名簿と台本;

/// この関数は、コマンドの指定を実行し、結果を出力して終了コードを返す。
pub(super) fn 指定を実行する(指定: &コマンドの指定) -> ExitCode {
    let 結果 = try_read名簿と台本(&指定.実行時アセット).and_then(|組| 判定の結果::try_new(組, &指定.章, &指定.時間帯));
    match 結果 {
        Ok(結果) => {
            print結果(&結果.to_json(), &結果.to行list(), 指定.出力);
            ExitCode::SUCCESS
        }
        Err(理由) => print失敗(&理由, 指定.出力),
    }
}
