//! @explain @contract @coupled @see 物語帳の `登場人物List`。登録した順に並べたものであり、登場人物の識別子が `登場人物List` の中で重ならない。
//!
//! 内容を替える操作は、新しい `登場人物List` か、替えられない理由を返す。作るときに識別子が重ならないことを確認するため、重なった `登場人物List` は作れない。
//! 台詞の話者が `登場人物List` に在ることは、この型では確認せず、物語帳が確認する。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第3段前半の実装の設計.md` の「編集ファイルの型と値の型」。

use blitz_design::{MValueObject, M不変Data};
use std::collections::HashSet;

use crate::{物語帳のコマンドの確認Error, 物語帳の確認Error, 登場人物, 登場人物名, 登場人物識別子};

/// @explain @contract 登場人物Listとは、物語帳の登場人物を登録した順に並べたもののことである。登場人物の識別子は重ならない。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct 登場人物List {
    登場人物list: Vec<登場人物>,
}

impl M不変Data for 登場人物List {}
impl MValueObject for 登場人物List {}

impl 登場人物List {
    // @explain 登場人物の並びから、識別子が重ならないことを確認して登場人物Listを作る。
    pub(crate) fn try_new(登場人物list: Vec<登場人物>) -> Result<Self, 物語帳の確認Error> {
        let mut 使用済み = HashSet::new();
        for 登場人物 in &登場人物list {
            if !使用済み.insert(登場人物.識別子()) {
                return Err(物語帳の確認Error::登場人物識別子が重複 { 識別子: 登場人物.識別子().clone() });
            }
        }
        Ok(Self { 登場人物list })
    }

    // @explain 登場人物。登録した順である。
    pub(crate) fn 登場人物list(&self) -> &[登場人物] {
        &self.登場人物list
    }

    pub(crate) fn find登場人物(&self, 識別子: &登場人物識別子) -> Option<&登場人物> {
        self.登場人物list.iter().find(|登場人物| 登場人物.識別子() == 識別子)
    }

    // @explain 識別子が合う登場人物。無ければ登場人物が無い失敗にする。登場人物が無い失敗は、ここだけで作る。
    pub(crate) fn try_find登場人物(&self, 識別子: &登場人物識別子) -> Result<&登場人物, 物語帳のコマンドの確認Error> {
        self.find登場人物(識別子).ok_or_else(|| 物語帳のコマンドの確認Error::登場人物が無い { 登場人物: 識別子.clone() })
    }

    // @explain @contract 末尾へ足した `登場人物List`。識別子が重なるなら断る。
    pub(crate) fn try_with足した登場人物(&self, 足す登場人物: &登場人物識別子, 名前: &登場人物名) -> Result<Self, 物語帳のコマンドの確認Error> {
        if self.find登場人物(足す登場人物).is_some() {
            return Err(物語帳のコマンドの確認Error::新しい登場人物識別子が重複 { 識別子: 足す登場人物.clone() });
        }
        let mut 登場人物list = self.登場人物list.clone();
        登場人物list.push(登場人物::new(足す登場人物.clone(), 名前.clone()));
        Ok(Self { 登場人物list })
    }

    // @explain 名前だけを替えた `登場人物List`。台詞は識別子で指すため、台詞は書き換えない。
    pub(crate) fn try_with名前を変えた登場人物(&self, 対象の登場人物: &登場人物識別子, 新しい名前: &登場人物名) -> Result<Self, 物語帳のコマンドの確認Error> {
        self.try_find登場人物(対象の登場人物)?;
        let 登場人物list = self.登場人物list.iter();
        let 替えた = 登場人物list.map(|既存| {
            if 既存.識別子() == 対象の登場人物 {
                登場人物::new(対象の登場人物.clone(), 新しい名前.clone())
            } else {
                既存.clone()
            }
        });
        Ok(Self { 登場人物list: 替えた.collect() })
    }

    // @explain @coupled 登場人物を除いた `登場人物List`。台詞の話者として使われているかは、物語帳が確認する。
    pub(crate) fn try_with除いた登場人物(&self, 消す登場人物: &登場人物識別子) -> Result<Self, 物語帳のコマンドの確認Error> {
        self.try_find登場人物(消す登場人物)?;
        Ok(Self {
            登場人物list: self.登場人物list.iter().filter(|既存| 既存.識別子() != 消す登場人物).cloned().collect(),
        })
    }
}
