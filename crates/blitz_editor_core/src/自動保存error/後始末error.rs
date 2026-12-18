//! @explain 自動保存の書き込みか名前の変更と、その後の削除か書き直しがともに失敗したとき、理由を1件の文にまとめる。

use std::{fmt::Display, io};

use crate::保存先の入出力Error;

#[derive(Debug, thiserror::Error)]
pub(crate) enum 後始末Error {
    #[error("古い場所の自動保存のファイルも消せなかった: {0}")]
    古い場所の削除(io::Error),
    #[error("元の名前のファイルも消せなかった: {0}")]
    元の名前の削除(io::Error),
    #[error("元の名前へ書き直したが、保存済みのときの名前のファイルを消せなかった: {0}")]
    書き直した後の保存済み用のファイルの削除(io::Error),
    #[error("保存済みのときの名前のファイルも消せなかった: {0}")]
    書けなかった保存済み用のファイルの削除(io::Error),
    #[error("元の名前への書き直しにも失敗した: {0}")]
    元の名前への書き直し(保存先の入出力Error),
}

impl 後始末Error {
    pub(super) fn to失敗の文(先に起きた失敗: impl Display, 後始末: Option<Self>) -> String {
        match 後始末 {
            Some(後始末) => format!("{先に起きた失敗}。{後始末}"),
            None => 先に起きた失敗.to_string(),
        }
    }
}
