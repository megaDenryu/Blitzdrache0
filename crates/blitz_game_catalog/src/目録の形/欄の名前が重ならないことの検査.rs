//! @explain @contract 欄の名前が重ならないことの検査: 1つの記述が持つ欄の名前と旧名の全部に、同じ名前が2つ無いことを見る工程。受け取るのは名前の列、返すのは最初に重なった名前の Error である。
//! ゲームの物の型の記述とゲームのコンポーネントの記述が、作るときに同じ規則で呼ぶ。

use std::collections::BTreeSet;

use crate::{型とコンポーネントの記述の生成Error, 欄の名前};

// @contract 名前の列に同じ名前が2つあれば、2つ目に出てきた名前で拒む。
pub(super) fn check欄の名前が重ならない<'a>(名前list: impl Iterator<Item = &'a 欄の名前>) -> Result<(), 型とコンポーネントの記述の生成Error> {
    let mut 見た名前set = BTreeSet::new();
    for 名前 in 名前list {
        if !見た名前set.insert(名前) {
            return Err(型とコンポーネントの記述の生成Error::欄の名前が重なる(名前.clone()));
        }
    }
    Ok(())
}
