//! @explain 物語帳を借りて始め、同じ物語帳の章と話者を確認して閉じる章の編集セッション。

#[path = "物語帳の章の編集def/章の本文の編集def.rs"]
mod 章の本文の編集def;

use crate::{ブロック識別子, 意図メモ, 新しいブロック識別子, 物語帳, 物語帳のコマンドの確認Error, 物語帳の書き換え, 章Listの書き換え, 章識別子, 表題};
use 章の本文の編集def::章の本文の編集;

// @purpose 途中の操作では帳を変えないため、閉じずに破棄した場合は帳をそのまま保つ。
// 設計解釈マーカーを付けない。元の物語帳を借りた参照を持つ編集の途中であり、`M不変Data` が持てない参照を持つため。
#[must_use]
pub(crate) struct 物語帳の章の編集<'帳> {
    帳: &'帳 物語帳,
}

impl<'帳> 物語帳の章の編集<'帳> {
    pub(super) fn from物語帳(帳: &'帳 物語帳) -> Self {
        Self { 帳 }
    }

    pub(crate) fn try_章を足して閉じる(self, 章: &章識別子, 先頭: 新しいブロック識別子) -> Result<物語帳の書き換え, 物語帳のコマンドの確認Error> {
        let 書き換え = self.帳.章の並び().try_章を足す(章, 先頭)?;
        self.try_書き換えで閉じる(書き換え)
    }

    pub(crate) fn try_章を消して閉じる(self, 章: &章識別子) -> Result<物語帳の書き換え, 物語帳のコマンドの確認Error> {
        let 書き換え = self.帳.章の並び().try_章を消す(章)?;
        self.try_書き換えで閉じる(書き換え)
    }

    pub(crate) fn try_表題を変えて閉じる(self, 章: &章識別子, 表題: &表題) -> Result<物語帳の書き換え, 物語帳のコマンドの確認Error> {
        let 書き換え = self.帳.章の並び().try_章の表題を変える(章, 表題)?;
        self.try_書き換えで閉じる(書き換え)
    }

    pub(crate) fn try_意図メモを変えて閉じる(self, 章: &章識別子, メモ: &意図メモ) -> Result<物語帳の書き換え, 物語帳のコマンドの確認Error> {
        let 書き換え = self.帳.章の並び().try_章の意図メモを変える(章, メモ)?;
        self.try_書き換えで閉じる(書き換え)
    }

    pub(crate) fn try_章の本文の編集を始める(self, 章: &章識別子) -> Result<章の本文の編集<'帳>, 物語帳のコマンドの確認Error> {
        let 対象 = self.帳.章の並び().try_find章(章)?;
        Ok(章の本文の編集::from章(self, 対象))
    }

    pub(crate) fn try_ブロックを持つ章の本文の編集を始める(self, ブロック: &ブロック識別子) -> Result<章の本文の編集<'帳>, 物語帳のコマンドの確認Error> {
        let 対象 = self.帳.章の並び().try_findブロックを持つ章(ブロック)?;
        Ok(章の本文の編集::from章(self, 対象))
    }

    fn try_書き換えで閉じる(self, 書き換え: 章Listの書き換え) -> Result<物語帳の書き換え, 物語帳のコマンドの確認Error> {
        let 入るブロック = 書き換え.入る章().into_iter().flat_map(|章| 章.本文().ブロックlist());
        for 話者 in 入るブロック.filter_map(|ブロック| ブロック.中身().話者()) {
            self.帳.登場人物の並び().try_find登場人物(話者)?;
        }
        Ok(物語帳の書き換え::from章list(書き換え))
    }
}
