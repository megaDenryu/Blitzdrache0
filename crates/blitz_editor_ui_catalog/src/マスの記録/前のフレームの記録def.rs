//! 前のフレームの記録: マスの描き手の呼ばれ方を、前のフレームの記録から読んだ結果。

use blitz_design::{MValueObject, M不変Data};

use super::記録した種類def::記録した種類;

/// 前のフレームの記録とは、前のフレームで、マスの見本が描き手を呼んだ部品の種類を読んだ結果のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 前のフレームの記録 {
    /// 前のフレームの記録がまだ出ていない。最初のフレームか、画面のデザインを切り替えた直後である。
    まだ描いていない,
    /// 前のフレームで、描き手が呼ばれた。呼ばれた種類を、種類の順に持つ。
    描き手を呼んだ(Vec<記録した種類>),
    /// 前のフレームで、描き手は呼ばれなかった。部品は egui の見た目で描かれた。
    描き手を呼ばなかった,
}
impl M不変Data for 前のフレームの記録 {}
impl MValueObject for 前のフレームの記録 {}

impl 前のフレームの記録 {
    /// マスの注記に出す文。
    pub(crate) fn 注記の文(&self) -> String {
        match self {
            Self::まだ描いていない => "描き手の記録を待っている".to_owned(),
            Self::描き手を呼んだ(種類list) => format!("描き手が呼ばれた種類: {}", 種類list.iter().map(|種類| 種類.名前()).collect::<Vec<_>>().join("・")),
            Self::描き手を呼ばなかった => "描き手を呼ばない(素の egui の見た目)".to_owned(),
        }
    }
}
