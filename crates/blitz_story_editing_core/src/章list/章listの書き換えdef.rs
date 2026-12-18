//! @explain @contract `章List` の一部を、位置を指して挿す・除く・置き換える書き換え。適用すると、適用の前へ戻す逆の書き換えが得られる(挿すの逆は除く、置き換えるの逆は元の章への置き換え)。
//! 注意: 作れるのは `章List` だけであり、`章List` は作るときに識別子が重ならないことを確認する。位置は、確認を通した `章List` に対してだけ意味を持つ。

use super::章の位置def::章の位置;
use crate::章;
use blitz_design::{MValueObject, M不変Data};

/// @explain 章Listの書き換えとは、`章List` の一部を、位置を指して挿す・除く・置き換える操作を値で表したもののことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 章Listの書き換え {
    内容: 書き換えの内容,
}

impl M不変Data for 章Listの書き換え {}
impl MValueObject for 章Listの書き換え {}

#[derive(Debug, Clone, PartialEq, Eq)]
enum 書き換えの内容 {
    章を挿す { 位置: 章の位置, 章: 章 },
    章を除く { 位置: 章の位置 },
    章を置き換える { 位置: 章の位置, 章: 章 },
}

impl 章Listの書き換え {
    pub(super) fn from挿入(位置: 章の位置, 章: 章) -> Self {
        Self {
            内容: 書き換えの内容::章を挿す { 位置, 章 }
        }
    }

    pub(super) fn from除去(位置: 章の位置) -> Self {
        Self {
            内容: 書き換えの内容::章を除く { 位置 }
        }
    }

    pub(super) fn from置き換え(位置: 章の位置, 章: 章) -> Self {
        Self {
            内容: 書き換えの内容::章を置き換える { 位置, 章 },
        }
    }

    // @explain 書き換えた後に `章List` へ入る章。章を除く書き換えには無い。
    pub(crate) fn 入る章(&self) -> Option<&章> {
        match &self.内容 {
            書き換えの内容::章を挿す { 章, .. } | 書き換えの内容::章を置き換える { 章, .. } => Some(章),
            書き換えの内容::章を除く { .. } => None,
        }
    }

    // @explain @contract `章List` へ書き換えを適用し、書き換えの前へ戻す逆の書き換えを返す。失敗しない。
    // 前提: 書き換えは、この `章List` に対して作ったもの(取り消しなら、その書き換えを適用した直後の `章List` に対する逆の書き換え)である。位置が `章List` の外なら、前提が破れたバグであり panic する。
    pub(super) fn apply(self, 章list: &mut Vec<章>) -> Self {
        match self.内容 {
            書き換えの内容::章を挿す { 位置, 章 } => {
                assert!(
                    位置.添字() <= 章list.len(),
                    "章を挿す位置{}が `章List` の長さ{}を超えた。確認を通した書き換えを、確認済みの `章List` へ適用するという前提が破れた",
                    位置.添字(),
                    章list.len()
                );
                章list.insert(位置.添字(), 章);
                Self::from除去(位置)
            }
            書き換えの内容::章を除く { 位置 } => {
                assert!(
                    位置.添字() < 章list.len(),
                    "章を除く位置{}が `章List` の長さ{}以上である。確認を通した書き換えを、確認済みの `章List` へ適用するという前提が破れた",
                    位置.添字(),
                    章list.len()
                );
                Self::from挿入(位置, 章list.remove(位置.添字()))
            }
            書き換えの内容::章を置き換える { 位置, 章 } => {
                assert!(
                    位置.添字() < 章list.len(),
                    "章を置き換える位置{}が `章List` の長さ{}以上である。確認を通した書き換えを、確認済みの `章List` へ適用するという前提が破れた",
                    位置.添字(),
                    章list.len()
                );
                Self::from置き換え(位置, std::mem::replace(&mut 章list[位置.添字()], 章))
            }
        }
    }
}
