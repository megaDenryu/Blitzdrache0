//! 目標補正段の導出の回帰テストが共有する準備。ビンの位置と件数の組から輝度ヒストグラムを作る。

#![allow(clippy::unwrap_used)]

use crate::自動露出::{ビンの添字, ビン数, 画素件数, 輝度ヒストグラム};

pub(crate) const 中間のビン: u8 = 64;

pub(crate) fn 添字(値: u8) -> ビンの添字 {
    ビンの添字::try_new(値).unwrap()
}

impl 輝度ヒストグラム {
    pub(crate) fn fromテストのビンの位置と件数の組(組: &[(u8, u32)]) -> Self {
        let mut ビンの件数 = [画素件数::零件(); ビン数];
        for (位置, 件数) in 組 {
            ビンの件数[usize::from(*位置)] = 画素件数::new(*件数);
        }
        Self::from件数(ビンの件数, 画素件数::零件(), 画素件数::零件())
    }
}
