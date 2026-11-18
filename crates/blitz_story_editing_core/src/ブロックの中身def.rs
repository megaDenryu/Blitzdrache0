//! ブロックの中身。地の文・台詞・場面区切りの3つである。

use crate::{文, 登場人物識別子};
use blitz_design::{MValueObject, M不変Data};

/// ブロックの中身とは、本文の1ブロックが何であるかと、その文のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ブロックの中身 {
    /// 地の文。話者を持たない。
    地の文 {
        /// 地の文の文。
        文: 文,
    },
    /// 台詞。話者は物語帳の登場人物の識別子で指し、決めていないこともある。
    台詞 {
        /// 台詞の話者。`None` は話者を決めていないことを表す。
        話者: Option<登場人物識別子>,
        /// 台詞の文。
        文: 文,
    },
    /// 場面の区切り。文を持たない。
    場面区切り,
}

impl M不変Data for ブロックの中身 {}
impl MValueObject for ブロックの中身 {}

impl ブロックの中身 {
    /// 地の文と台詞が持つ文。場面区切りは文を持たない。
    pub fn 文(&self) -> Option<&文> {
        match self {
            Self::地の文 { 文 } | Self::台詞 { 文, .. } => Some(文),
            Self::場面区切り => None,
        }
    }

    /// 台詞の話者。台詞でないときと、話者を決めていない台詞のときは無い。
    pub fn 話者(&self) -> Option<&登場人物識別子> {
        match self {
            Self::台詞 { 話者, .. } => 話者.as_ref(),
            Self::地の文 { .. } | Self::場面区切り => None,
        }
    }

    // 文だけを替えた中身。種類と話者は保つ。場面区切りは文を持たないため作れない。
    pub(crate) fn with文(&self, 新しい文: 文) -> Option<Self> {
        match self {
            Self::地の文 { .. } => Some(Self::地の文 { 文: 新しい文 }),
            Self::台詞 { 話者, .. } => Some(Self::台詞 { 話者: 話者.clone(), 文: 新しい文 }),
            Self::場面区切り => None,
        }
    }

    // 話者だけを替えた台詞。文は保つ。台詞でないときは作れない。
    pub(crate) fn with話者(&self, 新しい話者: Option<登場人物識別子>) -> Option<Self> {
        match self {
            Self::台詞 { 文, .. } => Some(Self::台詞 { 話者: 新しい話者, 文: 文.clone() }),
            Self::地の文 { .. } | Self::場面区切り => None,
        }
    }

    // 地の文を話者を決めていない台詞へ、台詞を地の文へ切り替えた中身。文は残り、台詞の話者は消える。場面区切りは作れない。
    pub(crate) fn with種類の切り替え(&self) -> Option<Self> {
        match self {
            Self::地の文 { 文 } => Some(Self::台詞 { 話者: None, 文: 文.clone() }),
            Self::台詞 { 文, .. } => Some(Self::地の文 { 文: 文.clone() }),
            Self::場面区切り => None,
        }
    }

    // 文の後ろへ別の文を継ぎ足した中身。種類と話者は保つ。場面区切りは作れない。
    pub(crate) fn with末尾へ継ぎ足した文(&self, 継ぎ足す文: &文) -> Option<Self> {
        self.文().and_then(|元の文| self.with文(元の文.with末尾へ継ぎ足した文(継ぎ足す文)))
    }
}
