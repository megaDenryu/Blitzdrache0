//! 欄の名前が重ならないことの検査: 1つの記述が持つ欄の名前と旧名の全部に、同じ名前が2つ無いことを見る工程。受け取るのは名前の列、返すのは最初に重なった名前の Error である。
//! ゲームの物の型の記述とゲームのコンポーネントの記述が、作るときに同じ規則で呼ぶ。

use std::collections::BTreeSet;

use crate::{目録の記述の生成Error, 欄の名前};

// 名前の列に同じ名前が2つあれば、2つ目に出てきた名前で拒む。
pub(super) fn check欄の名前が重ならない<'a>(名前List: impl Iterator<Item = &'a 欄の名前>) -> Result<(), 目録の記述の生成Error> {
    let mut 見た名前Set = BTreeSet::new();
    for 名前 in 名前List {
        if !見た名前Set.insert(名前) {
            return Err(目録の記述の生成Error::欄の名前が重なる(名前.clone()));
        }
    }
    Ok(())
}
