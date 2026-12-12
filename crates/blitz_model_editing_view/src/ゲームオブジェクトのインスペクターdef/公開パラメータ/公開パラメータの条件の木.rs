//! 条件を持たない選択肢と、目録にある trait を並べる。

use blitz_editor_view::ファイルを映すパネルの操作;
use blitz_game_catalog::ゲームの物のtraitの不変の識別子;
use sengen_egui::{ノード, 子, 文字表示, 縦積み, 選択欄, 選択肢};

pub(super) fn 条件の木を組む(
    欄の鍵: &str,
    条件: Option<&ゲームの物のtraitの不変の識別子>,
    候補list: Vec<(ゲームの物のtraitの不変の識別子, String)>,
    通知: impl Fn(Option<ゲームの物のtraitの不変の識別子>) -> ファイルを映すパネルの操作,
) -> ノード<ファイルを映すパネルの操作> {
    let 今の条件 = 条件.map_or_else(
        || "条件なし".to_owned(),
        |条件| 候補list.iter().find(|(識別子, _)| 識別子 == 条件).map_or_else(|| 条件.as文字列().to_owned(), |(_, 名前)| 名前.clone()),
    );
    let 選択肢list = std::iter::once(選択肢("条件なし", 通知(None))).chain(候補list.into_iter().map(|(識別子, 名前)| 選択肢(名前, 通知(Some(識別子))))).collect();
    縦積み(子![文字表示("差し込み口の条件"), 選択欄(format!("{欄の鍵} 条件"), 今の条件, 選択肢list)]).into()
}
