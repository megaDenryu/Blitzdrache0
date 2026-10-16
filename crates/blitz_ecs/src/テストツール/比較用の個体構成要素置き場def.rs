//! 計測専用の比較用の個体構成要素置き場。実行時個体IDを鍵にした `HashMap` を型ごとに1つ持つ形であり、
//! 疎な集合(判断3)の数字と並べる比較対象としてだけ存在する。本番置き場の候補ではないため、
//! このモジュールは `#[cfg(test)]` の下にだけ置く。
//!
//! 標識となる`trait`(判断4)はまだ無いため、型引数に境界を課さない。
//! 参照: `_doc/設計/ゲーム世界の個体群の基盤.md`「判断8」。

#[path = "比較用の個体構成要素置き場def/比較用の個体構成要素置き場tests.rs"]
mod 比較用の個体構成要素置き場tests;
#[path = "比較用の個体構成要素置き場def/比較用の個体構成要素置き場の計測tests.rs"]
mod 比較用の個体構成要素置き場の計測tests;

use std::collections::HashMap;

use crate::本体::個体の識別と生存::ゲーム世界の実行時個体ID;

/// 比較用の個体構成要素置き場への追加が、値を入れたかどうか。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 比較用の個体構成要素置き場への追加の結果Kind {
    追加した,
    既に持っていたため追加しなかった,
}

/// 実行時個体IDから型Tの値を探す、計測の比較対象としての置き場。
pub(crate) struct 比較用の個体構成要素置き場<T> {
    個体ごとの値map: HashMap<ゲーム世界の実行時個体ID, T>,
}

impl<T> 比較用の個体構成要素置き場<T> {
    pub(crate) fn new() -> Self {
        Self { 個体ごとの値map: HashMap::new() }
    }

    /// 個体へ値を追加する。その個体が既にこの型を持っていたなら追加せず、渡された値を捨てる。
    /// この置き場は計測専用であり復帰の経路を要さないため、捨てた値を返すメソッドを持たない。
    pub(crate) fn 追加する(&mut self, 個体: ゲーム世界の実行時個体ID, 値: T) -> 比較用の個体構成要素置き場への追加の結果Kind {
        if self.個体ごとの値map.contains_key(&個体) {
            return 比較用の個体構成要素置き場への追加の結果Kind::既に持っていたため追加しなかった;
        }
        self.個体ごとの値map.insert(個体, 値);
        比較用の個体構成要素置き場への追加の結果Kind::追加した
    }

    pub(crate) fn find値(&self, 個体: ゲーム世界の実行時個体ID) -> Option<&T> {
        self.個体ごとの値map.get(&個体)
    }

    pub(crate) fn 削除する(&mut self, 個体: ゲーム世界の実行時個体ID) -> Option<T> {
        self.個体ごとの値map.remove(&個体)
    }

    pub(crate) fn 件数(&self) -> usize {
        self.個体ごとの値map.len()
    }

    /// この置き場が持つ全個体を走査する。並びは`HashMap`の並びであり、実行時個体IDの昇順ではない。
    /// 注意: この比較用の個体構成要素置き場は、HashMapの走査を測るため、契約25(走査の順序がIDの昇順で決まる)を満たさない。
    pub(crate) fn iter個体(&self) -> impl Iterator<Item = (ゲーム世界の実行時個体ID, &T)> {
        self.個体ごとの値map.iter().map(|(個体, 値)| (*個体, 値))
    }

    /// 自分と相手の両方が値を持つ個体だけを走査する。自分を走査して相手の値mapを1件ずつ探す形である。
    pub(crate) fn iter両方を持つ個体<'a, U>(&'a self, 相手: &'a 比較用の個体構成要素置き場<U>) -> impl Iterator<Item = (ゲーム世界の実行時個体ID, &'a T, &'a U)> {
        self.iter個体().filter_map(|(個体, 値)| 相手.find値(個体).map(|相手の値| (個体, 値, 相手の値)))
    }
}
