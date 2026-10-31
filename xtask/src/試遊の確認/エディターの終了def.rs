//! エディターの終了: 置き場のエディターを `--playtest-load-check` で起こしたときの、終わり方。
//!
//! 終了コードの約束は、成功が0、記録との照らし合わせで断ったときが2、そのほかの失敗が1である(`_doc/設計/試遊のDLLの実装の設計.md` の5節)。
//! エディターのクレートへ依存しない xtask が、約束の数を持ち直す。1は「そのほかの失敗」に入れ、強制終了などコードを持たない終わり方も同じ選択肢で言う。

use std::fmt;
use std::process::ExitStatus;

/// 約束の終了コードのうち、成功。
const 成功の終了コード: i32 = 0;
/// 約束の終了コードのうち、ゲームのDLLが記録と合わずに断ったとき。
const 照合で断った終了コード: i32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum エディターの終了 {
    成功,
    照合で断った,
    そのほかの失敗 { 終了コード: Option<i32> },
}

impl エディターの終了 {
    pub(super) fn from終了状態(状態: ExitStatus) -> Self {
        match 状態.code() {
            Some(成功の終了コード) => Self::成功,
            Some(照合で断った終了コード) => Self::照合で断った,
            終了コード => Self::そのほかの失敗 { 終了コード },
        }
    }
}

impl fmt::Display for エディターの終了 {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::成功 => write!(書き手, "成功(終了コード{成功の終了コード})"),
            Self::照合で断った => write!(書き手, "ビルドの記録との照らし合わせで断った(終了コード{照合で断った終了コード})"),
            Self::そのほかの失敗 { 終了コード: Some(コード) } => write!(書き手, "そのほかの失敗(終了コード{コード})"),
            Self::そのほかの失敗 { 終了コード: None } => write!(書き手, "そのほかの失敗(終了コードを持たない終わり方)"),
        }
    }
}
