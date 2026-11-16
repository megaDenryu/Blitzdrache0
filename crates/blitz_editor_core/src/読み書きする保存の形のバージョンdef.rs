//! 形式ごとに読み書きするバージョンの宣言と、読んだ組の確認。

use crate::{保存の形のバージョン, 保存の形のバージョンの確認Error};
use blitz_design::{MValueObject, M不変Data};

/// 読み書きする保存の形のバージョンとは、このプログラムが読む組と書く組を1つに定めた値のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 読み書きする保存の形のバージョン {
    バージョン: 保存の形のバージョン,
}

impl M不変Data for 読み書きする保存の形のバージョン {}
impl MValueObject for 読み書きする保存の形のバージョン {}

impl 読み書きする保存の形のバージョン {
    /// 読み書きする組から作る。
    pub const fn new(バージョン: 保存の形のバージョン) -> Self {
        Self { バージョン }
    }

    /// このプログラムが読み書きする組。
    pub const fn バージョン(&self) -> 保存の形のバージョン {
        self.バージョン
    }

    /// 同じ組だけを受け入れ、違う組は古いか新しいかを添えて断る。
    pub fn check読めるか(&self, 読んだ: 保存の形のバージョン) -> Result<(), 保存の形のバージョンの確認Error> {
        match 読んだ.cmp(&self.バージョン) {
            std::cmp::Ordering::Less => Err(保存の形のバージョンの確認Error::古い {
                読んだ, 読み書きする: self.バージョン
            }),
            std::cmp::Ordering::Equal => Ok(()),
            std::cmp::Ordering::Greater => Err(保存の形のバージョンの確認Error::新しい {
                読んだ, 読み書きする: self.バージョン
            }),
        }
    }
}
