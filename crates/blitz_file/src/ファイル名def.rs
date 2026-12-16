//! ファイル名: ファイル1つの名前を表す値。拡張子の区切りの点(最後の点。名前の先頭の点は数えない)より前の本体はディレクトリ名と同じ規則に従い、後の拡張子は空でない。
//! 先頭の点だけを持つ名前(`.gitignore`)は、拡張子を持たず、全体が本体である。先頭の点は隠しファイルの印であり、拡張子の区切りではない。
//!
//! 本体と拡張子を別のフィールドへ分けず1つの文字列で持つのは、ディスク上の名前が1つの文字列であり、分けて持つと組み直す箇所が増えるためである。
//! 本体と拡張子の規則は作るときに検査し終えている。

use std::borrow::Cow;
use std::fmt;

use super::名前の字の検査;
use super::名前を作れない理由def::名前の生成Error;
use super::拡張子def::拡張子;

/// ファイル1つの名前。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ファイル名(Cow<'static, str>);

impl ファイル名 {
    /// 定数の名前から作る。名前が規則を破ると、定数式の中ではコンパイルが止まる。
    ///
    /// 注意: 破れたときに `panic!` へ落ちるのは、このメソッドがコンパイル時の定数にしか使われず、破れが到達したらプログラムのバグだからである。
    pub const fn new(名前: &'static str) -> Self {
        match 名前の字の検査::checkファイル名(名前) {
            Ok(()) => Self(Cow::Borrowed(名前)),
            Err(理由) => panic!("{}", 理由.説明()),
        }
    }

    /// 実行時に決まった名前から作る。規則を破れば作れない理由を返す。
    pub fn try_new(名前: String) -> Result<Self, 名前の生成Error> {
        名前の字の検査::checkファイル名(&名前)?;
        Ok(Self(Cow::Owned(名前)))
    }

    /// 実行時に決まった本体の名前と、定数の拡張子を点でつないだ名前から作る。つないだ名前が規則を破れば作れない理由を返す。
    pub fn try_from本体と拡張子(本体: &str, 拡張子: 拡張子) -> Result<Self, 名前の生成Error> {
        Self::try_new(format!("{本体}.{拡張子}"))
    }

    /// 拡張子の区切りの点より後ろがこの拡張子か。先頭の点だけを持つ名前は拡張子を持たない。
    pub fn この拡張子を持つか(&self, 期待する拡張子: 拡張子) -> bool {
        名前の字の検査::find拡張子の区切りの点の位置(self.0.as_bytes()).is_some_and(|位置| self.0.get(位置 + 1..) == Some(期待する拡張子.文字列()))
    }

    pub(crate) fn 文字列(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ファイル名 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        フォーマッタ.write_str(&self.0)
    }
}
