//! @proof @external @explain 読んだプレハブから組んだ、ベイクに渡す実行用のプレハブと、組む途中で出た知らせと断られた理由。
//! 実行用のプレハブはコンパイラへ渡すと所有権が移り、手元に残らない。ベイクしたプレハブの表記は、実行用のプレハブから結果を作るときに1回だけ写す。

use blitz_design::M不変Data;
use blitz_engine::実行用プレハブ;

use crate::{プレハブのベイクの知らせ, プレハブのベイク結果, 読めなかったか断られたプレハブ};

#[derive(Clone)]
pub(crate) struct 組んだプレハブ {
    実行用のプレハブlist: Vec<実行用プレハブ>,
    知らせlist: Vec<プレハブのベイクの知らせ>,
    読めなかったか断られたプレハブlist: Vec<読めなかったか断られたプレハブ>,
}

impl M不変Data for 組んだプレハブ {}

impl 組んだプレハブ {
    pub(crate) fn from実行用のプレハブと知らせと断られた理由(
        実行用のプレハブlist: Vec<実行用プレハブ>, 知らせlist: Vec<プレハブのベイクの知らせ>, 読めなかったか断られたプレハブlist: Vec<読めなかったか断られたプレハブ>
    ) -> Self {
        Self {
            実行用のプレハブlist,
            知らせlist,
            読めなかったか断られたプレハブlist,
        }
    }

    /// @explain 書き出しの結果に並べるプレハブのベイク結果。ベイクしたプレハブの表記は、実行用のプレハブの元のプレハブから写す。
    pub(crate) fn toベイク結果(&self) -> プレハブのベイク結果 {
        let 表記list = self.実行用のプレハブlist.iter().map(|プレハブ| プレハブ.元のプレハブ().clone()).collect();
        プレハブのベイク結果::new(表記list, self.知らせlist.clone(), self.読めなかったか断られたプレハブlist.clone())
    }

    pub(crate) fn into実行用のプレハブlist(self) -> Vec<実行用プレハブ> {
        self.実行用のプレハブlist
    }
}
