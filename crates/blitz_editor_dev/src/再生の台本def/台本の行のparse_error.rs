//! @explain 台本の行のparseError: 台本の1行を「経過秒 操作 引数」として読めなかった理由。再生の台本のparseError が、行番号と行の文字列と一緒に知らせる。

use thiserror::Error;

/// @explain 台本の行のparseErrorとは、経過秒か操作の語か引数を読めなかったか、ゲームが押している間だけ読むキーを「押して離す」に書いたことである。
#[derive(Debug, Error)]
pub(crate) enum 台本の行のparseError {
    #[error("経過秒か操作の語か引数を読めない")]
    読めない,
    #[error("{名前} は、ゲームが押している間だけ読むキーなので、同じ描画で押して離すと何も起きない。押す と 離す を別の行に分け、間に時間を空ける")]
    押して離しても効かないキー { 名前: String },
}
