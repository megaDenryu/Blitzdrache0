//! DLLの操作のエラーで、失敗した操作を文字列で増やさない。

use std::fmt;

/// OSが行うDLLの操作の種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ゲームのDLLの操作Kind {
    /// DLLを読み込む。
    読み込み,
    /// 公開名から入口の関数を読む。
    入口の検索,
    /// DLLをプロセスから外す。
    取り外し,
}

impl fmt::Display for ゲームのDLLの操作Kind {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.write_str(match self {
            Self::読み込み => "読み込み",
            Self::入口の検索 => "入口の検索",
            Self::取り外し => "取り外し",
        })
    }
}
