//! @explain @contract @purpose ディレクトリ名: ディレクトリの名前1つを表す値。空でなく、区切り文字(斜線・逆斜線・コロン)と `..` を含まず、`.` だけでない。
//!
//! 定数から作るメソッドと実行時の文字列から作るメソッドの2つを持つ。定数から作るメソッドは `const fn` であり、破れをコンパイルの失敗として出す。
//! 実行時の文字列から作るメソッドは、編集データのように実行時に決まる名前(チャンクの番号・建物定義ID)のためにあり、破れを値で返す。
//! 中身を `Cow` で持つのは、定数の名前を複製せずに借り、実行時の名前だけを所有するためである。

use std::borrow::Cow;
use std::fmt;

use super::名前の字の検査;
use super::名前を作れない理由def::名前の生成Error;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ディレクトリ名(Cow<'static, str>);

impl ディレクトリ名 {
    /// @explain @contract @purpose 定数の名前から作る。名前が規則を破ると、定数式の中ではコンパイルが止まる。
    ///
    /// 注意: 破れたときに `panic!` へ落ちるのは、このメソッドがコンパイル時の定数にしか使われず、破れが到達したらプログラムのバグだからである。
    pub const fn new(名前: &'static str) -> Self {
        match 名前の字の検査::checkディレクトリ名(名前) {
            Ok(()) => Self(Cow::Borrowed(名前)),
            Err(理由) => panic!("{}", 理由.説明()),
        }
    }

    /// @explain @contract 実行時に決まった名前から作る。規則を破れば作れない理由を返す。
    pub fn try_new(名前: String) -> Result<Self, 名前の生成Error> {
        名前の字の検査::checkディレクトリ名(&名前)?;
        Ok(Self(Cow::Owned(名前)))
    }

    pub(crate) fn 文字列(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ディレクトリ名 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.write_str(&self.0)
    }
}
