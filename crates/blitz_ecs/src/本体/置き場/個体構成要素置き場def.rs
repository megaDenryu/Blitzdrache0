//! 個体構成要素置き場: 同じ型の個体構成要素を実行時個体IDに対応付けて保持する疎な集合。
//! スロットの添字から密な列の位置を引く疎な配列と密な列のIDの側は疎な集合の索引(`疎な集合の索引def.rs`)が持ち、
//! この型は索引が返す位置で同じ並びの値の列を持つ。格納の方式はこの型の内部の選択であり、個体構成要素の型はこれを知らない(契約10)。
//!
//! 注意: 密な列の並びは、構造変更の反映の境界の外では常に実行時個体IDの昇順である(契約25)。取り除きと追加で並びが
//! 崩れたことは索引が覚え、反映の境界が `密な列を添字の昇順へ並べ直す` を呼んで戻す。並びの崩れた状態での走査は
//! バグであり、走査はそれを panic で止める。
//! 参照: `_doc/設計/ゲーム世界の個体群の基盤.md`「判断3」。

#[path = "個体構成要素置き場def/error.rs"]
mod error;
#[path = "個体構成要素置き場def/order.rs"]
mod order;
#[cfg(test)]
#[path = "個体構成要素置き場def/個体構成要素置き場tests.rs"]
mod 個体構成要素置き場tests;
#[path = "個体構成要素置き場def/密な列の位置def.rs"]
mod 密な列の位置def;
#[path = "個体構成要素置き場def/添字の昇順の順列def.rs"]
mod 添字の昇順の順列def;
#[path = "個体構成要素置き場def/疎な集合の索引def.rs"]
mod 疎な集合の索引def;

use std::mem::size_of;

use crate::本体::個体の識別と生存::ゲーム世界の実行時個体ID;
use crate::本体::個体構成要素;
pub use error::個体構成要素の追加Error;
use 疎な集合の索引def::疎な集合の索引;

/// 型Tの個体構成要素を実行時個体IDに対応付けて持つ疎な集合。
pub struct 個体構成要素置き場<T: 個体構成要素> {
    索引: 疎な集合の索引,
    密な値list: Vec<T>,
}

impl<T: 個体構成要素> 個体構成要素置き場<T> {
    pub(crate) fn new() -> Self {
        Self {
            索引: 疎な集合の索引::new(),
            密な値list: Vec::new(),
        }
    }

    /// 個体へ値を追加する。その個体が既にこの型を持っていれば拒む(契約11)。
    pub(crate) fn try_追加する(&mut self, 個体: ゲーム世界の実行時個体ID, 値: T) -> Result<(), 個体構成要素の追加Error> {
        let Some(位置) = self.索引.追加する(個体) else {
            return Err(個体構成要素の追加Error::既に同じ型を持っている {
                個体, 型の名前: std::any::type_name::<T>()
            });
        };
        if 位置 != self.密な値list.len() {
            panic!("索引が返した位置{位置}が値の列の末尾{}と違う(索引と値の列は同じ並びを保つ)", self.密な値list.len())
        }
        self.密な値list.push(値);
        Ok(())
    }

    pub(crate) fn find値(&self, 個体: ゲーム世界の実行時個体ID) -> Option<&T> {
        self.索引.find密な列の位置(個体).map(|位置| &self.密な値list[位置])
    }

    pub(crate) fn find値mut(&mut self, 個体: ゲーム世界の実行時個体ID) -> Option<&mut T> {
        self.索引.find密な列の位置(個体).map(|位置| &mut self.密な値list[位置])
    }

    /// 個体の値を取り除いて返す。索引が密な列の末尾を空いた位置へ動かしたなら、値の列も同じ入れ替えをする。
    pub(crate) fn 取り除く(&mut self, 個体: ゲーム世界の実行時個体ID) -> Option<T> {
        let 位置 = self.索引.取り除く(個体)?;
        Some(self.密な値list.swap_remove(位置))
    }

    pub(crate) fn 件数(&self) -> usize {
        self.密な値list.len()
    }

    /// 疎な配列と密な列が確保しているバイト数。中身の件数でなく確保ぶんを数えるのは、常時占有する量を答えるためである。
    pub(crate) fn 占有量のバイト数(&self) -> usize {
        self.索引.占有量のバイト数() + self.密な値list.capacity() * size_of::<T>()
    }
}
