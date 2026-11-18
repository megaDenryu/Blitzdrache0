//! 章の本文を構成するブロック。

use crate::{ブロックの中身, ブロック識別子, 文, 文の中の位置, 新しいブロック識別子, 物語帳のコマンドの確認Error, 登場人物識別子};
use blitz_design::{MEntity, M不変Data, M不変Entity};

/// ブロックとは、章の本文を構成する1単位のことである。識別子と中身を持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ブロック {
    識別子: ブロック識別子,
    中身: ブロックの中身,
}

impl M不変Data for ブロック {}
impl M不変Entity for ブロック {}
impl MEntity for ブロック {
    type 識別子 = ブロック識別子;

    fn 識別子(&self) -> &ブロック識別子 {
        &self.識別子
    }
}

impl ブロック {
    /// 識別子と中身からブロックを作る。識別子が帳の中で重ならないことは物語帳が確かめる。
    pub fn new(識別子: ブロック識別子, 中身: ブロックの中身) -> Self {
        Self { 識別子, 中身 }
    }

    // 識別子を持つ空の地の文のブロック。章を足すとき・章のブロックが尽きたとき・場面区切りの後ろへ入れるときに作る。
    pub(crate) fn from識別子の空の地の文(識別子: ブロック識別子) -> Self {
        Self::new(識別子, ブロックの中身::地の文 { 文: 文::default() })
    }

    /// ブロックの識別子。
    pub fn 識別子(&self) -> &ブロック識別子 {
        &self.識別子
    }

    /// ブロックの中身。
    pub fn 中身(&self) -> &ブロックの中身 {
        &self.中身
    }

    // 地の文と台詞が持つ文。場面区切りは断る。
    pub(crate) fn try_文(&self) -> Result<&文, 物語帳のコマンドの確認Error> {
        self.中身.文().ok_or_else(|| self.場面区切りは文を持たない())
    }

    // 文だけを替えたブロック。台詞の話者は保つ。場面区切りは断る。
    pub(crate) fn try_with文(&self, 新しい文: 文) -> Result<Self, 物語帳のコマンドの確認Error> {
        self.場面区切りを断って作る(self.中身.with文(新しい文))
    }

    // 話者だけを替えたブロック。文は保つ。台詞でないブロックは断る。
    pub(crate) fn try_with話者(&self, 新しい話者: Option<登場人物識別子>) -> Result<Self, 物語帳のコマンドの確認Error> {
        let 新しい中身 = self.中身.with話者(新しい話者);
        新しい中身
            .map(|中身| Self::new(self.識別子.clone(), 中身))
            .ok_or_else(|| 物語帳のコマンドの確認Error::台詞でないブロックは話者を持たない { ブロック: self.識別子.clone() })
    }

    // 地の文を話者を決めていない台詞へ、台詞を地の文へ切り替えたブロック。場面区切りは断る。
    pub(crate) fn try_with種類の切り替え(&self) -> Result<Self, 物語帳のコマンドの確認Error> {
        self.場面区切りを断って作る(self.中身.with種類の切り替え())
    }

    // 文を位置で2つに割り、前半を元の識別子のブロックに、後半を同じ種類の新しいブロックにする。台詞は話者を引き継ぐ。場面区切りと、文の長さを超える位置は断る。
    pub(crate) fn try_分割(&self, 位置: 文の中の位置, 後半の識別子: 新しいブロック識別子) -> Result<(Self, Self), 物語帳のコマンドの確認Error> {
        let 元の文 = self.try_文()?;
        let (前半, 後半) = 元の文.位置で割る(位置).ok_or_else(|| 物語帳のコマンドの確認Error::分割の位置が文の長さを超える {
            ブロック: self.識別子.clone(),
            位置,
            末尾の位置: 文の中の位置::new(元の文.文字数()),
        })?;
        let (前の中身, 後の中身) = self.中身.with文(前半).zip(self.中身.with文(後半)).ok_or_else(|| self.場面区切りは文を持たない())?;
        Ok((Self::new(self.識別子.clone(), 前の中身), Self::new(後半の識別子.into識別子(), 後の中身)))
    }

    fn 場面区切りを断って作る(&self, 新しい中身: Option<ブロックの中身>) -> Result<Self, 物語帳のコマンドの確認Error> {
        新しい中身.map(|中身| Self::new(self.識別子.clone(), 中身)).ok_or_else(|| self.場面区切りは文を持たない())
    }

    fn 場面区切りは文を持たない(&self) -> 物語帳のコマンドの確認Error {
        物語帳のコマンドの確認Error::場面区切りは文を持たない { ブロック: self.識別子.clone() }
    }
}
