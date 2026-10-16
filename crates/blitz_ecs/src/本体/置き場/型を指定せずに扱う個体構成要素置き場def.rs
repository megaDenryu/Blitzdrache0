//! 型を指定せずに扱う個体構成要素置き場: 個体群が型ごとの置き場を1つの列で持つための、型引数を持たない`trait`。
//! 指定した型の置き場の取り出しは `std::any::Any` で行い、型の識別を鍵にした索引がどの列の添字にどの型があるかを知る。
//! この`trait`が持つのは、個体群が型を知らずに行う操作(個体が消えるときの取り除き・型の名前と件数と占有量・並べ直し)だけである。
//! 参照: `_doc/設計/ゲーム世界の個体群の基盤.md`「判断5」。

use std::any::Any;

use crate::本体::個体の識別と生存::ゲーム世界の実行時個体ID;
use crate::本体::個体構成要素;
use crate::本体::置き場::個体構成要素置き場;

/// 型を指定せずに個体の値を取り除いたときの、取り除けたかどうか。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 個体の値の取り除きの結果Kind {
    取り除き済み,
    不在,
}

pub(crate) trait 型を指定せずに扱う個体構成要素置き場: Send + Sync {
    /// 個体が持つこの型の値を取り除く。持っていなければ何もしない。
    fn 個体の値を取り除く(&mut self, 個体: ゲーム世界の実行時個体ID) -> 個体の値の取り除きの結果Kind;
    fn 型の名前(&self) -> &'static str;
    fn 件数(&self) -> usize;
    fn 占有量のバイト数(&self) -> usize;
    fn 密な列を添字の昇順へ並べ直す(&mut self);
    fn as型の確認用の参照(&self) -> &dyn Any;
    fn as型の確認用の参照mut(&mut self) -> &mut dyn Any;
}

impl<T: 個体構成要素> 型を指定せずに扱う個体構成要素置き場 for 個体構成要素置き場<T> {
    fn 個体の値を取り除く(&mut self, 個体: ゲーム世界の実行時個体ID) -> 個体の値の取り除きの結果Kind {
        match self.取り除く(個体) {
            Some(_取り除いた値) => 個体の値の取り除きの結果Kind::取り除き済み,
            None => 個体の値の取り除きの結果Kind::不在,
        }
    }

    fn 型の名前(&self) -> &'static str {
        std::any::type_name::<T>()
    }

    fn 件数(&self) -> usize {
        個体構成要素置き場::件数(self)
    }

    fn 占有量のバイト数(&self) -> usize {
        個体構成要素置き場::占有量のバイト数(self)
    }

    fn 密な列を添字の昇順へ並べ直す(&mut self) {
        個体構成要素置き場::密な列を添字の昇順へ並べ直す(self);
    }

    fn as型の確認用の参照(&self) -> &dyn Any {
        self
    }

    fn as型の確認用の参照mut(&mut self) -> &mut dyn Any {
        self
    }
}
