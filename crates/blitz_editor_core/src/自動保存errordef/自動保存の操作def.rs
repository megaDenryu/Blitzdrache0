//! 自動保存のファイルに対して行う操作の区別。失敗の文が、何ができなかったかを言うために使う。クレートの外へ出さない。

use blitz_design::{MValueObject, M不変Data};

// 自動保存のファイルに対して行う操作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 自動保存の操作 {
    書く,
    消す,
    戻す,
    書くスレッドを起こす,
}

impl M不変Data for 自動保存の操作 {}
impl MValueObject for 自動保存の操作 {}

impl 自動保存の操作 {
    // その操作ができなかったことを言う文の末尾。
    pub(crate) fn できなかった文(self) -> &'static str {
        match self {
            Self::書く => "書けなかった",
            Self::消す => "消せなかった",
            Self::戻す => "戻せなかった",
            Self::書くスレッドを起こす => "書くスレッドを起こせなかった",
        }
    }
}
