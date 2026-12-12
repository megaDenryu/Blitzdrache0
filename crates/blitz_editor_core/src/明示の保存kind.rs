//! 明示の保存が、普通の保存か名前を付けて保存かの区別。層3 が記録(ログ)へ書く操作の名前を選ぶためだけに使う。書き手が自動保存のファイルの保存先を替えるかは、この区別でなく、書けた保存先の実体で決める。
//! 参照: `_doc/設計/開いているファイルが外で動いたときの扱いの実装の設計.md`「判断 E8」。

use blitz_design::{MValueObject, M不変Data};

use crate::記録する操作def::記録する操作;

// 明示の保存が、普通の保存か名前を付けて保存かの区別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 明示の保存Kind {
    保存,
    名前を付けて保存,
}

impl M不変Data for 明示の保存Kind {}
impl MValueObject for 明示の保存Kind {}

impl 明示の保存Kind {
    // 記録へ前後を書くときの操作。
    pub(crate) fn to記録する操作(self) -> 記録する操作 {
        match self {
            Self::保存 => 記録する操作::保存,
            Self::名前を付けて保存 => 記録する操作::名前を付けて保存,
        }
    }
}
