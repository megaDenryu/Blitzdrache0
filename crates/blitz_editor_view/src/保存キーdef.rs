//! @explain @contract @purpose @see 保存キー: ツールバーの構成を保存するときに、操作登録表(`エディターの操作の一覧`)の1行を指す文字列。
//!
//! 保存キーは、行ごとに文字列で明示し、操作の識別子(列挙の選択肢の名前)からは作らない。識別子の日本語の名前を付け替えても、保存したツールバーの構成が別の行を指したり読めなくなったりしないためである。英小文字にするのは、日本語の語の付け替え(機械的な置き換えを含む)に巻き込まれないためである。
//! いったん出した保存キーは変えない。保存した構成との約束だからである。
//! 参照: `_doc/設計/エディターの起動とメニューの設計.md`「1. 操作登録表」、`_doc/設計/エディターの操作の入口の実装の設計.md`。

use blitz_design::{MValueObject, M不変Data};

/// @explain 保存キーとは、ツールバーの構成を保存するときに、操作登録表の1行を指す、行ごとに明示した文字列のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct 保存キー(&'static str);
impl M不変Data for 保存キー {}
impl MValueObject for 保存キー {}

impl 保存キー {
    /// @explain 操作登録表の行に書いた文字列から作る。
    pub const fn from表記(表記: &'static str) -> Self {
        Self(表記)
    }

    pub fn 表記(self) -> &'static str {
        self.0
    }
}
