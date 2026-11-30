//! 前のフレームの記録: マスの描き手の呼ばれ方を、前のフレームの記録から読んだ結果。

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use super::呼ばれた部品の記録def::呼ばれた部品の記録;

/// 前のフレームの記録とは、前のフレームで、マスの見本が描き手を呼んだ部品の記録を読んだ結果のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum 前のフレームの記録 {
    /// 前のフレームの記録がまだ出ていない。最初のフレームか、画面のデザインを切り替えた直後である。
    まだ描いていない,
    /// 前のフレームで、描き手が呼ばれた。呼ばれた部品の記録を、呼ばれた順に、同じ記録を1つにまとめて持つ。
    描き手を呼んだ(Vec<呼ばれた部品の記録>),
    /// 前のフレームで、描き手は呼ばれなかった。部品は egui の見た目で描かれた。
    描き手を呼ばなかった,
}
impl M不変Data for 前のフレームの記録 {}
impl MValueObject for 前のフレームの記録 {}

impl 前のフレームの記録 {
    /// マスの注記に出す行。描き手が呼ばれたときは、呼ばれた種類の1行の後に、部品ごとの文字の測りの行を続ける。
    pub(crate) fn 注記の文list(&self) -> Vec<String> {
        match self {
            Self::まだ描いていない => vec!["描き手の記録を待っている".to_owned()],
            Self::描き手を呼んだ(記録list) => {
                let 種類set: BTreeSet<_> = 記録list.iter().map(呼ばれた部品の記録::種類).collect();
                let 種類の文 = format!("描き手が呼ばれた種類: {}", 種類set.iter().map(|種類| 種類.名前()).collect::<Vec<_>>().join("・"));
                std::iter::once(種類の文).chain(記録list.iter().flat_map(呼ばれた部品の記録::測りの注記の文list)).collect()
            }
            Self::描き手を呼ばなかった => vec!["描き手を呼ばない(素の egui の見た目)".to_owned()],
        }
    }
}
