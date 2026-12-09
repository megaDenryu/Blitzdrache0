//! つながりの相手: 人物のつながりの1件。ファイルを持つ人物から相手の人物への、片方向の指し先。

use blitz_design::{MValueObject, M不変Data};

use crate::{人物の名前, 人物の識別子, 空でない文字列};

/// つながりの相手とは、人物から相手の人物への片方向のつながりを1件表す値のことである。相手の識別子を持ち、書く人が読むための名前の控えと関係の文は省略してよい。相手の人物がフォルダーにいなくても誤りではない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct つながりの相手 {
    識別子: 人物の識別子,
    名前: Option<人物の名前>,
    関係: Option<空でない文字列>,
}

impl M不変Data for つながりの相手 {}
impl MValueObject for つながりの相手 {}

impl つながりの相手 {
    /// 相手の識別子から作る。名前の控えも関係も持たない。
    pub fn new(識別子: 人物の識別子) -> Self {
        Self { 識別子, 名前: None, 関係: None }
    }

    /// 名前の控えを置き換えたつながりの相手。
    #[must_use]
    pub fn with名前(self, 名前: 人物の名前) -> Self {
        Self { 名前: Some(名前), ..self }
    }

    /// 関係の文を置き換えた相手。
    #[must_use]
    pub fn with関係(self, 関係: 空でない文字列) -> Self {
        Self { 関係: Some(関係), ..self }
    }

    /// 相手の識別子。
    pub fn 識別子(&self) -> &人物の識別子 {
        &self.識別子
    }

    /// 書く人が読むための、相手の名前の控え。書かれていなければ None を返す。
    pub fn 名前(&self) -> Option<&人物の名前> {
        self.名前.as_ref()
    }

    /// 相手との関係の文。書いていなければ無い。
    pub fn 関係(&self) -> Option<&空でない文字列> {
        self.関係.as_ref()
    }
}
