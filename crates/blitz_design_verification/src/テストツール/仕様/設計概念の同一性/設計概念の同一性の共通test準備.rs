//! @explain 設計概念の同一性の見本とテストで共通に使う、見本の行・失敗の文の集め方・識別子とノードの組み立て・破れた行の理由の受け渡し。判定の本体は持たない。

use crate::{設計概念の識別子, 設計概念ノード};

pub(super) struct 見本の行 {
    pub(super) 名前: &'static str,
    pub(super) 破れ: fn() -> Vec<String>,
}

pub(super) fn 型のノード(名前: &str) -> 設計概念ノード {
    設計概念ノード::from型のモジュールパスと名前("blitz_esca::traveler", 名前)
}

pub(super) fn トレイトのノード(名前: &str) -> 設計概念ノード {
    設計概念ノード::fromトレイトのモジュールパスと名前("blitz_esca::traveler", 名前)
}

pub(super) fn 項目の識別子(名前: &str) -> 設計概念の識別子 {
    設計概念の識別子::from_rustの項目のモジュールパスと名前("blitz_esca::traveler", 名前)
}

pub(super) fn 破れていれば(破れ: &mut Vec<String>, 破れているか: bool, 理由: &str) {
    if 破れているか {
        破れ.push(理由.to_string());
    }
}

pub(super) fn 失敗の文を集める(見本一覧: Vec<見本の行>) -> Vec<String> {
    見本一覧
        .into_iter()
        .flat_map(|見本| {
            let 名前 = 見本.名前;
            (見本.破れ)().into_iter().map(move |理由| format!("見本「{名前}」: {理由}")).collect::<Vec<String>>()
        })
        .collect()
}
