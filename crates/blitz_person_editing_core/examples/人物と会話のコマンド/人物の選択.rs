//! @explain `--person` の絞り込み。読んだフォルダーの全員(人物の識別子の昇順)か、指定した1人を選ぶ。

use blitz_person_editing_core::{人物の識別子, 読んだ人物のフォルダー, 進行に照らした人物};

/// @explain この関数は、絞り込みが無ければ全員を、あれば指定の人物を返す。指定の人物がフォルダーに無ければ、理由の文を返す。
pub(super) fn try_人物を選ぶ<'フォルダー>(フォルダー: &'フォルダー 読んだ人物のフォルダー, 指定: Option<&人物の識別子>) -> Result<Vec<進行に照らした人物<'フォルダー>>, String> {
    let 全員: Vec<進行に照らした人物<'フォルダー>> = フォルダー.iter進行に照らした人物().collect();
    let Some(指定) = 指定 else {
        return Ok(全員);
    };
    let 該当list: Vec<進行に照らした人物<'フォルダー>> = 全員.into_iter().filter(|人物| 人物.定義().識別子() == 指定).collect();
    if 該当list.is_empty() {
        return Err(format!("人物 {} は人物のフォルダーに無い", 指定.文字列()));
    }
    Ok(該当list)
}
