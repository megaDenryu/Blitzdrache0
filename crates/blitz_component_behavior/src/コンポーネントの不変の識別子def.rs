//! コンポーネントの不変の識別子: コンポーネントの型名を変えても変わらないよう、ゲームのコードが derive の属性で指定する文字列。
//! 目録クレートの `ゲームのコンポーネントの不変の識別子` と同じ文字列を持つ。こちらはコードに書いた文字列を参照するだけで、ファイルからは読み込まない。

use blitz_design::{MEntityIdentifier, MValueObject, M不変Data};

/// コンポーネントの不変の識別子とは、コンポーネントの型名を変えても変わらない1文字以上の文字列のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct コンポーネントの不変の識別子(&'static str);

impl M不変Data for コンポーネントの不変の識別子 {}
impl MValueObject for コンポーネントの不変の識別子 {}
impl MEntityIdentifier for コンポーネントの不変の識別子 {}

impl コンポーネントの不変の識別子 {
    /// コードに書いた文字列から作る。空文字列は derive 属性の書き誤りであり、定数評価時にエラーで止まる。
    pub const fn from文字列(文字列: &'static str) -> Self {
        assert!(!文字列.is_empty(), "コンポーネントの不変の識別子は1文字以上でなければならない");
        Self(文字列)
    }

    /// 識別子の文字列。
    pub const fn as文字列(&self) -> &'static str {
        self.0
    }
}
