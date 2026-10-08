//! 拡張子: ファイル名の最後の点より後ろを、点を除いて表す値。空でなく、区切り文字と点を含まない。
//!
//! 拡張子は道具やファイルの種類ごとに決まった定数であり、実行時に作る口を持たない。

use std::fmt;

use super::名前の字の検査;

/// 点を除いた拡張子。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 拡張子(&'static str);

impl 拡張子 {
    /// 定数の拡張子から作る。拡張子が規則を破ると、定数の文脈ではコンパイルが止まる。
    ///
    /// 注意: 破れたときに `panic!` へ落ちるのは、この口がコンパイル時の定数にしか使われず、破れが到達したらプログラムのバグだからである。
    pub const fn 生成する(表記: &'static str) -> Self {
        match 名前の字の検査::拡張子として確かめる(表記) {
            Ok(()) => Self(表記),
            Err(理由) => panic!("{}", 理由.説明()),
        }
    }

    pub(crate) const fn 文字列(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for 拡張子 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.write_str(self.0)
    }
}
