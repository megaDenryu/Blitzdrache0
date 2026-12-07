//! 前のフレームの記録: マスの描き手の呼ばれ方を、前のフレームの記録から読んだ結果。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};

use super::描き手が呼ばれた部品の記録def::描き手が呼ばれた部品の記録;
use super::記録した部品の種類def::記録した部品の種類;

/// 前のフレームの記録とは、前のフレームでマスの見本を描いたときに、描き手が呼ばれたかどうかの結果と、呼ばれた部品の記録のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum 前のフレームの記録 {
    /// 前のフレームの記録がまだ出ていない。最初のフレームか、画面のデザインを切り替えた直後である。
    まだ描いていない,
    /// 前のフレームで描き手が呼ばれた。描き手が呼ばれた部品の記録を、呼ばれた順に、重複を除いて持つ。
    描き手を呼んだ(Vec<描き手が呼ばれた部品の記録>),
    /// 前のフレームで、描き手は呼ばれなかった。部品は egui の見た目で描かれた。
    描き手を呼ばなかった,
}
impl M不変Data for 前のフレームの記録 {}
impl MValueObject for 前のフレームの記録 {}

impl 前のフレームの記録 {
    /// マスの注記に出す行。描き手が呼ばれたときは、呼ばれた種類の1行の後に、部品ごとの文字の計測の行を続ける。
    pub(crate) fn 注記の行list(&self) -> Vec<String> {
        match self {
            Self::まだ描いていない => vec!["描き手の記録を待っている".to_owned()],
            Self::描き手を呼んだ(記録list) => 描き手を呼んだときの注記の行list(記録list),
            Self::描き手を呼ばなかった => vec!["描き手を呼ばない(素の egui の見た目)".to_owned()],
        }
    }
}

// 同じ種類の部品の記録が2つ以上あるマスでは、見出しに種類ごとの番号(呼ばれた順、1から)を付け、どの部品の行かを見分けられるようにする。値が同じ部品は1つの記録にまとまるので、番号は値の違う記録の順である。
fn 描き手を呼んだときの注記の行list(記録list: &[描き手が呼ばれた部品の記録]) -> Vec<String> {
    let mut 種類ごとの数: BTreeMap<記録した部品の種類, usize> = BTreeMap::new();
    for 記録 in 記録list {
        *種類ごとの数.entry(記録.種類()).or_default() += 1;
    }
    let 種類の行 = format!("描き手が呼ばれた部品の種類: {}", 種類ごとの数.keys().map(|種類| 種類.名前()).collect::<Vec<_>>().join("・"));
    let mut 種類ごとの番号: BTreeMap<記録した部品の種類, usize> = BTreeMap::new();
    let mut 行list = vec![種類の行];
    for 記録 in 記録list {
        let 番号 = 種類ごとの番号.entry(記録.種類()).or_default();
        *番号 += 1;
        let 見出し = if 種類ごとの数.get(&記録.種類()).copied().unwrap_or_default() > 1 {
            format!("{}{}", 記録.種類().名前(), 番号)
        } else {
            記録.種類().名前().to_owned()
        };
        行list.extend(記録.計測の注記の行list(&見出し));
    }
    行list
}
