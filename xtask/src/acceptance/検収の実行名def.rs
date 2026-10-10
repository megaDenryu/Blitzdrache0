//! 検収の実行名: 1回の実行を指す名前。読み戻しの書き出し先の基準名になり、失敗の文面ではその実行を名指す。
//!
//! 2つの役割を1つの型で持つのは、どの入口でも同じ文字列が両方に使われているためである。別々の裸の`&str`で
//! 配ると、書き出し先を組む名前と文面に出す名前が食い違った入口が作れてしまい、
//! 失敗の文面が指す実行のファイルが見つからなくなる。
//!
//! 検証を構築時に行うのは、この文字列がWindowsのファイル名になるためである。使えない文字列でも起動までは成功し、
//! 破れは書き出しの後の読み戻しで初めて出る。受け入れる文字列の決め事は`validation`が持ち、
//! 実行時の構築と原文の構築がどちらもそこを通る。

#[path = "検収の実行名def/validation.rs"]
pub(super) mod validation;
#[cfg(test)]
#[path = "検収の実行名def/使っている実行名tests.rs"]
mod 使っている実行名tests;
#[cfg(test)]
#[path = "検収の実行名def/検証tests.rs"]
mod 検証tests;
#[cfg(test)]
#[path = "検収の実行名def/違反している文字tests.rs"]
mod 違反している文字tests;

use std::borrow::Cow;

use super::error::検収Error;
use validation::実行名の確認Error;

/// 文字列を所有する形にするのは、この値を書き出し先と終了時報告と誤りの型がそのまま持つためである。
/// 借用で配ると、持つ側が`String`へ剥がして持ち直すことになり、型のまま運べなくなる。
/// 原文のリテラルは借りたまま持てるため、固定の名前に確保の費用は掛からない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 検収の実行名(Cow<'static, str>);

impl 検収の実行名 {
    /// 実行時に組み立てた文字列から作る。破れは型付きエラーで返す。
    pub fn try_new(文字列: &str) -> Result<Self, 検収Error> {
        match validation::check実行名(文字列) {
            None => Ok(Self(Cow::Owned(文字列.to_string()))),
            Some(破れ) => Err(破れ.into検収Error(文字列)),
        }
    }

    /// 原文のリテラルから作る。実行のたびに組み立てない固定の名前がこの口を通る。
    ///
    /// 注意: 破れは書き誤りであるため、定数として使う限りコンパイル時に落ちる。
    pub const fn from定数(文字列: &'static str) -> Self {
        match validation::check実行名(文字列) {
            None => Self(Cow::Borrowed(文字列)),
            Some(実行名の確認Error::空である) => panic!("検収の実行名が空である"),
            Some(実行名の確認Error::使えない文字を含む) => {
                panic!("検収の実行名が使えない文字を含む(英数字と下線とハイフンだけを置ける)")
            }
            Some(実行名の確認Error::予約された装置の名前である) => panic!("検収の実行名が予約された装置の名前である"),
        }
    }

    /// 書き出し先の基準名と失敗の文面へ埋めるための文字列。生の文字列へ戻るのはここだけである。
    pub(super) fn 文字列(&self) -> &str {
        &self.0
    }
}

impl 実行名の確認Error {
    /// 破れの選択肢を、どこがどう破れているかを添えた誤りへ写す。破れた文字を探し直すのは、
    /// 検査が`const fn`であり選択肢に値を持てないためである。
    fn into検収Error(self, 文字列: &str) -> 検収Error {
        match self {
            実行名の確認Error::空である => 検収Error::検収の実行名が空である,
            実行名の確認Error::使えない文字を含む => 検収Error::検収の実行名が使えない文字を含む {
                名前: 文字列.to_string(),
                文字: 最初の使えない文字(文字列),
            },
            実行名の確認Error::予約された装置の名前である => 検収Error::検収の実行名が予約された装置の名前である { 名前: 文字列.to_string() },
        }
    }
}

/// 文字列の中で最初に許可の集合から外れる文字。
///
/// 注意: バイトで探してはならない。ASCII以外の文字はUTF-8で複数バイトになるため、先頭バイトを文字へ写すと
/// 元の文字と無関係な文字を名指す(`対`の先頭バイトは`å`になる)。文字で走査し、ASCIIへ収まらない文字は
/// その時点で許可の集合の外である。
fn 最初の使えない文字(文字列: &str) -> char {
    文字列.chars().find(|文字| !u8::try_from(*文字).is_ok_and(validation::使ってよい文字か)).unwrap_or('?')
}

impl std::fmt::Display for 検収の実行名 {
    fn fmt(&self, 書き手: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(書き手, "{}", self.0)
    }
}
