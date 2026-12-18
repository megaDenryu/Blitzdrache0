//! @explain @purpose @see ゲームのpanicの本文: 読み込み器が、ゲームの値の呼び出しの panic を DLL の外へ投げ直すときの中身の型。
//! 投げ直す中身を `String` でなくこの型にするのは、捕まえる側が中身の型だけで「ゲームが止まった」かを決め、レンダラーやエディター自身の panic(中身が `String` や `&str`)を取り違えないためである。
//! 受け止める関数もこの型に置く。中身の型を知るのはこのクレートだけであり、捕まえる側が型の判定を書き写さずに済むためである。
//! 参照: `_doc/設計/試遊のエディターの再生の実装の設計.md` の3.6。

use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};

/// @explain ゲームのpanicの本文とは、ゲームの値の呼び出しが panic したとき、読み込み器が DLL の外の文字列へ写して投げ直す本文のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ゲームのpanicの本文 {
    本文: String,
}

impl ゲームのpanicの本文 {
    pub(crate) fn from文字列(本文: String) -> Self {
        Self { 本文 }
    }

    /// @explain 本文の全文。ログへ書く。
    pub fn 本文(&self) -> &str {
        &self.本文
    }

    /// @explain 本文の1行目。お知らせ欄へ出す。本文が空なら空の文字列である。
    pub fn 最初の行(&self) -> &str {
        self.本文.lines().next().unwrap_or_default()
    }

    /// @explain @purpose 呼び出しを1つの `catch_unwind` で包む。panic の中身がゲームのpanicの本文なら本文を返し、ほかの中身は `resume_unwind` でそのまま投げ直す。
    /// 範囲でなく中身の型で決めるため、包んだ呼び出しの中でレンダラーやエディター自身が panic しても、ゲームの停止として扱わない。
    pub fn 受け止める<T>(呼び出し: impl FnOnce() -> T) -> Result<T, Self> {
        match catch_unwind(AssertUnwindSafe(呼び出し)) {
            Ok(値) => Ok(値),
            Err(中身) => match 中身.downcast::<Self>() {
                Ok(本文) => Err(*本文),
                Err(ほかの中身) => resume_unwind(ほかの中身),
            },
        }
    }
}
