//! @explain @contract @coupled 物語編集の道具の編集ファイル。改訂番号と、確認を通った `登場人物List` と `章List` の組である。
//!
//! 識別子がそれぞれの `List` の中で重ならないことは、`登場人物List` と `章List` のそれぞれが守る(`章List` はブロックの識別子が全部の章を通して重ならないことも守る)。物語帳が守るのは、両方にまたがる「台詞の話者が `登場人物List` に在ること」である。
//! 作る入口は `try_new` と、書き換えの確認だけである。章の編集は、元の物語帳を借りるセッションから始め、同じ物語帳の章の重なりと台詞の話者を確認してから閉じる。
//! 保存の内容から読むときの空の識別子は、保存の形の素データの変換が `物語帳の確認Error` の空の選択肢で断る。

#[path = "物語帳def/物語帳の書き換えdef.rs"]
mod 物語帳の書き換えdef;

pub use 物語帳の書き換えdef::物語帳の書き換え;

#[path = "物語帳def/物語帳の章の編集def.rs"]
mod 物語帳の章の編集def;
use blitz_design::{MModelState, M不変Data};
use 物語帳の章の編集def::物語帳の章の編集;

use blitz_editor_core::ファイルの拡張子;

use crate::{ブロックの中身, 改訂番号, 物語帳のコマンドの確認Error, 物語帳の確認Error, 登場人物, 登場人物List, 章, 章List};

/// @explain @contract 物語帳とは、確認を通った `登場人物List` と `章List` と改訂番号の組のことである。台詞の話者は `登場人物List` に在ることが確認済みである。新しく作る物語帳(`Default`)は、改訂0で、登場人物も章も無い。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct 物語帳 {
    改訂: 改訂番号,
    登場人物: 登場人物List,
    章: 章List,
}

impl M不変Data for 物語帳 {}
impl MModelState for 物語帳 {}

impl 物語帳 {
    /// @purpose 物語帳に付ける拡張子。保存先の選択の画面の絞り込みと、保存先へ拡張子を補うときに使う。
    pub const 保存先の拡張子: ファイルの拡張子 = ファイルの拡張子::new("blitzstory");

    /// @explain 改訂番号と登場人物の並びと章の並びから、物語帳の不変条件を確認して物語帳を作る。
    pub fn try_new(改訂: 改訂番号, 登場人物list: Vec<登場人物>, 章list: Vec<章>) -> Result<Self, 物語帳の確認Error> {
        let (登場人物, 章) = (登場人物List::try_new(登場人物list)?, 章List::try_new(章list)?);
        check台詞の話者が登録されている(&登場人物, &章)?;
        Ok(Self { 改訂, 登場人物, 章 })
    }

    pub fn 改訂(&self) -> 改訂番号 {
        self.改訂
    }

    /// @explain 登場人物の並び。登録した順である。
    pub fn 登場人物list(&self) -> &[登場人物] {
        self.登場人物.登場人物list()
    }

    /// @explain 章の並び。読む順である。
    pub fn 章list(&self) -> &[章] {
        self.章.章list()
    }

    // @purpose 内部の `登場人物List`。コマンドの確認が、`登場人物List` を替える操作を呼ぶために使う。
    pub(crate) fn 登場人物の並び(&self) -> &登場人物List {
        &self.登場人物
    }

    // @purpose 内部の `章List`。コマンドの確認が、`章List` を書き換える書き換えを作るために使う。
    pub(crate) fn 章の並び(&self) -> &章List {
        &self.章
    }

    // @explain @contract セッションはこの物語帳を借り、書き換えをこの物語帳だけで確認して閉じる。
    pub(crate) fn 章の編集を始める(&self) -> 物語帳の章の編集<'_> {
        物語帳の章の編集::from物語帳(self)
    }

    // @explain @contract `登場人物List` の置き換えを、物語帳の書き換えにする。置き換えた後の `登場人物List` に無い話者を持つ台詞があるなら断る。
    pub(crate) fn check登場人物listの置き換え(&self, 新しい並び: 登場人物List) -> Result<物語帳の書き換え, 物語帳のコマンドの確認Error> {
        let mut 全部のブロック = self.章.章list().iter().flat_map(|章| 章.本文().ブロックlist());
        let 話者を失う台詞 = 全部のブロック.find_map(|ブロック| ブロック.中身().話者().filter(|話者| 新しい並び.find登場人物(話者).is_none()).map(|話者| (ブロック, 話者)));
        if let Some((台詞, 話者)) = 話者を失う台詞 {
            return Err(物語帳のコマンドの確認Error::話者として使われている登場人物は消せない {
                登場人物: 話者.clone(),
                名前: self.登場人物.try_find登場人物(話者)?.名前().clone(),
                ブロック: 台詞.識別子().clone(),
            });
        }
        Ok(物語帳の書き換え::from登場人物list(新しい並び))
    }
}

fn check台詞の話者が登録されている(登場人物: &登場人物List, 章: &章List) -> Result<(), 物語帳の確認Error> {
    for ブロック in 章.章list().iter().flat_map(|章| 章.本文().ブロックlist()) {
        let ブロックの中身::台詞 { 話者: Some(話者), .. } = ブロック.中身() else {
            continue;
        };
        if 登場人物.find登場人物(話者).is_none() {
            return Err(物語帳の確認Error::台詞の話者が未登録 {
                ブロック識別子: ブロック.識別子().clone(),
                話者: 話者.clone(),
            });
        }
    }
    Ok(())
}
