//! @explain @see 当て先の辺の選択: 単独の面取りの当て先の選び方から、入力のメッシュで対象となる辺の番号の集まりを探す計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 当て先の選び方の値は `当て先の選び方def.rs` が持ち、このファイルは、入力(選び方とメッシュ)から答え(辺の番号の集まり)を返す1つの計算だけを持つ。

use std::collections::BTreeSet;

use super::当て先の選び方;
use crate::{位相つきのメッシュ, 属性の値List, 属性の名前, 属性の鍵, 要素の領域, 辺の番号};

impl 当て先の選び方 {
    /// @explain @contract 入力のメッシュで対象となる辺の番号の集まりを探す。全部なら全部の辺である。グループなら、辺の領域のそのグループで値が真になっている辺である。グループが無いか、値が真の辺が1つも無いとき、当て先を失ったため None を返す。
    pub(crate) fn find対象の辺set(&self, 入力: &位相つきのメッシュ) -> Option<BTreeSet<辺の番号>> {
        let 辺set: BTreeSet<辺の番号> = match self {
            Self::全部 => 入力.辺list().iter辺の番号と辺().map(|(番号, _)| 番号).collect(),
            Self::グループ(名前) => {
                let 鍵 = 属性の鍵::from名前と領域(属性の名前::グループ(名前.clone()), 要素の領域::辺);
                match 入力.属性map().値list(&鍵).and_then(属性の値List::真偽list) {
                    Some(選ばれているかlist) => 入力.辺list().iter辺の番号と辺().zip(選ばれているかlist).filter(|(_, 選ばれているか)| **選ばれているか).map(|((番号, _), _)| 番号).collect(),
                    None => BTreeSet::new(),
                }
            }
        };
        if 辺set.is_empty() { None } else { Some(辺set) }
    }
}
