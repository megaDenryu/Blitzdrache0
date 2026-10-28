//! 場面区切りを入れるときに新しく作る、互いに異なる2つのブロックの識別子。

#[path = "場面区切りの新しいブロックdef/場面区切りのブロック識別子parameterdef.rs"]
mod 場面区切りのブロック識別子parameterdef;
pub(crate) use 場面区切りのブロック識別子parameterdef::場面区切りのブロック識別子Parameter;

use crate::{ブロック, ブロックの中身, ブロック識別子, 物語帳のコマンドの確認Error};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 場面区切りの新しいブロック {
    区切り: ブロック識別子,
    続き: ブロック識別子,
}

impl 場面区切りの新しいブロック {
    pub(crate) fn try_from指定(指定: 場面区切りのブロック識別子Parameter<'_>) -> Result<Self, 物語帳のコマンドの確認Error> {
        let 場面区切りのブロック識別子Parameter::識別子 { 区切り, 続き } = 指定;
        if 区切り == 続き {
            return Err(物語帳のコマンドの確認Error::新しいブロック識別子どうしが重複 { 識別子: 区切り.clone() });
        }
        Ok(Self {
            区切り: 区切り.clone(), 続き: 続き.clone()
        })
    }

    pub(crate) fn 区切りのブロック(&self) -> ブロック {
        ブロック::new(self.区切り.clone(), ブロックの中身::場面区切り)
    }

    pub(crate) fn 続きの地の文のブロック(&self) -> ブロック {
        ブロック::from識別子の空の地の文(self.続き.clone())
    }
}
