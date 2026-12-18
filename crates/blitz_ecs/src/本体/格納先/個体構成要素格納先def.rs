//! @explain @contract @see 個体構成要素格納先: 同じ型の個体構成要素を実行時個体IDに対応付けて保持する疎な集合。
//! スロットの添字から密な列の位置を探す疎な配列と密な列のIDの側は疎な集合の索引(`疎な集合の索引def.rs`)が持ち、
//! この型は索引が返す位置で同じ並び順の値の列を持つ。格納の方式はこの型の内部の選択であり、個体構成要素の型はこれを知らない(契約10)。
//!
//! 注意: 密な列は反映の境界の外で常に実行時個体IDの昇順である。索引は追加と取り除きによる並び順の崩れを覚え、反映の途中が並べ直してから返す。
//! 格納先は走査と構造変更を同じ型の中で持ち、並び順が崩れたままの走査をpanicで止める。
//! 参照: `_doc/設計/ゲーム世界の個体群の基盤.md`「判断3」。

#[path = "個体構成要素格納先def/error.rs"]
mod error;
#[path = "個体構成要素格納先def/密な列の位置def.rs"]
mod 密な列の位置def;
#[path = "個体構成要素格納先def/添字の昇順の順列def.rs"]
mod 添字の昇順の順列def;
#[path = "個体構成要素格納先def/疎な集合の索引def.rs"]
mod 疎な集合の索引def;

use std::mem::size_of;

use crate::本体::個体の識別と生存::ゲーム世界の実行時個体ID;
use crate::本体::個体構成要素;
use crate::本体::問い合わせ::実行時個体IDの昇順の走査;
use error::個体構成要素の追加Error;
use 疎な集合の索引def::疎な集合の索引;

/// @explain 型Tの個体構成要素を実行時個体IDに対応付けて持つ疎な集合。
pub struct 個体構成要素格納先<T: 個体構成要素> {
    索引: 疎な集合の索引,
    密な値list: Vec<T>,
}

impl<T: 個体構成要素> 個体構成要素格納先<T> {
    pub fn new() -> Self {
        Self {
            索引: 疎な集合の索引::new(),
            密な値list: Vec::new(),
        }
    }

    /// @explain @contract 個体へ値を追加する。その個体が既にこの型を持っていれば拒む(契約11)。
    pub(in crate::本体) fn try_追加する(&mut self, 個体: ゲーム世界の実行時個体ID, 値: T) -> Result<(), 個体構成要素の追加Error> {
        let Some(位置) = self.索引.追加する(個体) else {
            return Err(個体構成要素の追加Error::既に同じ型を持っている {
                個体, 型の名前: std::any::type_name::<T>()
            });
        };
        if 位置 != self.密な値list.len() {
            panic!("索引が返した位置{位置}が値の列の末尾{}と違う(索引と値の列は同じ並び順を保つ)", self.密な値list.len())
        }
        self.密な値list.push(値);
        Ok(())
    }

    /// @explain 個体が持つ値を読む。世代が違う個体には不在を返す。
    pub fn find値(&self, 個体: ゲーム世界の実行時個体ID) -> Option<&T> {
        self.索引.find密な列の位置(個体).map(|位置| &self.密な値list[位置])
    }

    /// @explain @contract 個体が持つ値を可変に貸す。値の有無と列の構造は変えない。
    pub fn find値mut(&mut self, 個体: ゲーム世界の実行時個体ID) -> Option<&mut T> {
        self.索引.find密な列の位置(個体).map(|位置| &mut self.密な値list[位置])
    }

    /// @explain 個体の値を取り除いて返す。索引が密な列の末尾を空いた位置へ動かしたなら、値の列も同じ入れ替えをする。
    pub(in crate::本体) fn 値を取り除く(&mut self, 個体: ゲーム世界の実行時個体ID) -> Option<T> {
        let 位置 = self.索引.個体を取り除く(個体)?;
        Some(self.密な値list.swap_remove(位置))
    }

    pub fn 件数(&self) -> usize {
        self.密な値list.len()
    }

    /// @explain @purpose 疎な配列と密な列が確保しているバイト数。中身の件数でなく確保ぶんを数えるのは、常時占有する量を答えるためである。
    pub fn 占有量のバイト数(&self) -> usize {
        self.索引.占有量のバイト数() + self.密な値list.capacity() * size_of::<T>()
    }

    /// @explain @contract 全個体と値をIDの昇順で貸す。反映途中の並び順の崩れはpanicで止める。
    pub fn iter実行時個体idの昇順(&self) -> 実行時個体IDの昇順の走査<impl Iterator<Item = (ゲーム世界の実行時個体ID, &T)>> {
        self.索引.並びが崩れていないことを確かめる(std::any::type_name::<T>());
        実行時個体IDの昇順の走査::from昇順に並んだ走査(self.索引.密な個体list().iter().copied().zip(self.密な値list.iter()))
    }

    /// @explain 全個体と可変の値をIDの昇順で貸す。
    pub fn iter実行時個体idの昇順mut(&mut self) -> 実行時個体IDの昇順の走査<impl Iterator<Item = (ゲーム世界の実行時個体ID, &mut T)>> {
        self.索引.並びが崩れていないことを確かめる(std::any::type_name::<T>());
        実行時個体IDの昇順の走査::from昇順に並んだ走査(self.索引.密な個体list().iter().copied().zip(self.密な値list.iter_mut()))
    }

    pub(in crate::本体) fn 密な列を添字の昇順へ並べ直す(&mut self) {
        if let Some(順列) = self.索引.添字の昇順へ並べ直す() {
            順列.apply列(&mut self.密な値list);
        }
    }
}

impl<T: 個体構成要素> Default for 個体構成要素格納先<T> {
    fn default() -> Self {
        Self::new()
    }
}
