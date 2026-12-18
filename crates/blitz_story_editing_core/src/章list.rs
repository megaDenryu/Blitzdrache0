//! @explain @contract @coupled @see 物語帳の `章List`。章を読む順に並べたものであり、章の識別子と、全部の章のブロックの識別子が、`章List` の中で重ならない。
//!
//! 重ならないことは、作るとき(`try_new`)と、`章List` を書き換える書き換えを作るときに確認する。章を挿す・置き換える書き換えは、入る章の識別子とブロックの識別子を、残る章と照らしてから作る。
//! 確認を通らない書き換えは作れないため、章を書き換える新しいコマンドが重なりの確認を忘れても、識別子が重なった `章List` にはならない。
//! 台詞の話者が `登場人物List` に在ることは、この型では確認せず、物語帳が確認する。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第3段前半の実装の設計.md` の「編集ファイルの型と値の型」。

#[path = "章list/入る章の重なりの確認.rs"]
mod 入る章の重なりの確認;
#[path = "章list/章listの書き換えdef.rs"]
mod 章listの書き換えdef;
#[path = "章list/章の位置def.rs"]
mod 章の位置def;
#[path = "章list/章の所在def.rs"]
mod 章の所在def;

use blitz_design::{MValueObject, M不変Data};
use std::collections::HashSet;

use 入る章の重なりの確認::check入る章の重なり;
pub(crate) use 章listの書き換えdef::章Listの書き換え;
use 章の位置def::章の位置;
use 章の所在def::章の所在;

use crate::{ブロック識別子, 意図メモ, 新しいブロック識別子, 物語帳のコマンドの確認Error, 物語帳の確認Error, 章, 章識別子, 表題};

/// @explain @contract 章Listとは、物語帳の章を読む順に並べたもののことである。章の識別子は重ならず、ブロックの識別子は全部の章を通して重ならない。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct 章List {
    章list: Vec<章>,
}

impl M不変Data for 章List {}
impl MValueObject for 章List {}

impl 章List {
    // @explain 章の並びから、識別子が重ならないことを確認して章Listを作る。章ごとに、章の識別子、その章のブロックの識別子の順に見る。
    pub(crate) fn try_new(章list: Vec<章>) -> Result<Self, 物語帳の確認Error> {
        let (mut 使用済みの章, mut 使用済みのブロック) = (HashSet::new(), HashSet::new());
        for 章 in &章list {
            if !使用済みの章.insert(章.識別子()) {
                return Err(物語帳の確認Error::章識別子が重複 { 識別子: 章.識別子().clone() });
            }
            for ブロック in 章.本文().ブロックlist() {
                if !使用済みのブロック.insert(ブロック.識別子()) {
                    return Err(物語帳の確認Error::ブロック識別子が重複 {
                        章識別子: 章.識別子().clone(),
                        識別子: ブロック.識別子().clone(),
                    });
                }
            }
        }
        Ok(Self { 章list })
    }

    // @explain 章。読む順である。
    pub(crate) fn 章list(&self) -> &[章] {
        &self.章list
    }

    // @explain `章List` の末尾へ、表題「第N章」(N は足す前の章の数に1を足した数)・空の意図メモ・空の地の文のブロック1つを持つ章を足す書き換え。
    pub(crate) fn try_章を足す(&self, 足す章: &章識別子, 先頭のブロック: 新しいブロック識別子) -> Result<章Listの書き換え, 物語帳のコマンドの確認Error> {
        let 新しい章 = 章::from新しい章(足す章.clone(), 表題::new(format!("第{}章", self.章list.len() + 1)), 先頭のブロック);
        self.check重なり(None, None, &新しい章)?;
        Ok(章Listの書き換え::from挿入(章の位置::new(self.章list.len()), 新しい章))
    }

    // @explain 章を本文ごと消す書き換え。
    pub(crate) fn try_章を消す(&self, 消す章: &章識別子) -> Result<章Listの書き換え, 物語帳のコマンドの確認Error> {
        Ok(章Listの書き換え::from除去(self.try_find章の所在(消す章)?.位置()))
    }

    // @explain 章の表題だけを替える書き換え。
    pub(crate) fn try_章の表題を変える(&self, 対象の章: &章識別子, 新しい表題: &表題) -> Result<章Listの書き換え, 物語帳のコマンドの確認Error> {
        let 所在 = self.try_find章の所在(対象の章)?;
        self.try_置き換える(&所在, 所在.章().with表題(新しい表題.clone()))
    }

    // @explain 章の意図メモだけを替える書き換え。
    pub(crate) fn try_章の意図メモを変える(&self, 対象の章: &章識別子, 新しい意図メモ: &意図メモ) -> Result<章Listの書き換え, 物語帳のコマンドの確認Error> {
        let 所在 = self.try_find章の所在(対象の章)?;
        self.try_置き換える(&所在, 所在.章().with意図メモ(新しい意図メモ.clone()))
    }

    pub(crate) fn try_find章(&self, 対象: &章識別子) -> Result<&章, 物語帳のコマンドの確認Error> {
        Ok(self.try_find章の所在(対象)?.章())
    }

    pub(crate) fn try_findブロックを持つ章(&self, 対象: &ブロック識別子) -> Result<&章, 物語帳のコマンドの確認Error> {
        Ok(self.try_findブロックを持つ章の所在(対象)?.章())
    }

    pub(crate) fn try_章を置き換える(&self, 対象: &章識別子, 新しい章: 章) -> Result<章Listの書き換え, 物語帳のコマンドの確認Error> {
        self.try_置き換える(&self.try_find章の所在(対象)?, 新しい章)
    }

    // @explain @contract `章List` へ書き換えを適用した新しい `章List` と、書き換えの前へ戻す逆の書き換えを返す。値をその場で書き換えない。
    pub(crate) fn apply(self, 書き換え: 章Listの書き換え) -> (Self, 章Listの書き換え) {
        let mut 章list = self.章list;
        let 逆の書き換え = 書き換え.apply(&mut 章list);
        (Self { 章list }, 逆の書き換え)
    }

    // @explain 識別子が合う章の所在。無ければ章が無い失敗にする。
    fn try_find章の所在(&self, 識別子: &章識別子) -> Result<章の所在<'_>, 物語帳のコマンドの確認Error> {
        self.find所在(|章| 章.識別子() == 識別子).ok_or_else(|| 物語帳のコマンドの確認Error::章が無い { 章: 識別子.clone() })
    }

    // @explain 識別子が合うブロックを持つ章の所在。無ければブロックが無い失敗にする。
    fn try_findブロックを持つ章の所在(&self, ブロック: &ブロック識別子) -> Result<章の所在<'_>, 物語帳のコマンドの確認Error> {
        self.find所在(|章| 章.本文().findブロック(ブロック).is_some())
            .ok_or_else(|| 物語帳のコマンドの確認Error::ブロックが無い { ブロック: ブロック.clone() })
    }

    fn find所在(&self, 合うか: impl Fn(&章) -> bool) -> Option<章の所在<'_>> {
        let (添字, 章) = self.章list.iter().enumerate().find(|(_, 章)| 合うか(章))?;
        Some(章の所在::new(章の位置::new(添字), 章))
    }

    fn try_置き換える(&self, 所在: &章の所在<'_>, 新しい章: 章) -> Result<章Listの書き換え, 物語帳のコマンドの確認Error> {
        self.check重なり(Some(所在.位置()), Some(所在.章()), &新しい章)?;
        Ok(章Listの書き換え::from置き換え(所在.位置(), 新しい章))
    }

    // @explain 入る章を、置き換える章(挿すときは無い)を除いた残る章と照らす。
    fn check重なり(&self, 置き換える位置: Option<章の位置>, 元の章: Option<&章>, 入る章: &章) -> Result<(), 物語帳のコマンドの確認Error> {
        let 残る章 = self.章list.iter().enumerate().filter(|(添字, _)| Some(章の位置::new(*添字)) != 置き換える位置).map(|(_, 章)| 章);
        check入る章の重なり(残る章, 元の章, 入る章)
    }
}
