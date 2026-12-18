//! @explain @coupled `blitz_app`が出す「空代表画素」の行を読む工程。受け取るのは終了時報告、返すのは行ごとの構造である。
//! 書式は`crates/blitz_app/src/reports/空の代表画素/row.rs`とこの工程の間の契約であり、`大気のベイク済み画像/parse`と
//! 同じ「鍵=値」の語を空白で切る書式に揃えてある。

use crate::acceptance::{報告の行, 検収Error, 終了時報告};
use crate::報告の見出しdef::報告の見出し;

const 行の見出し: 報告の見出し = 報告の見出し::from定数("空代表画素 ");

pub(super) struct 代表画素行 {
    pub(super) 横: u32,
    pub(super) 縦: u32,
    pub(super) 期待: [f64; 3],
    pub(super) 実測: [f64; 3],
}

pub(super) fn try_読み取る(報告: &終了時報告) -> Result<Vec<代表画素行>, 検収Error> {
    let mut 一覧 = Vec::new();
    for 行 in 報告.見出しで始まる行の一覧(&行の見出し) {
        一覧.push(try_一行を読む(&行)?);
    }
    Ok(一覧)
}

fn try_一行を読む(行: &報告の行) -> Result<代表画素行, 検収Error> {
    Ok(代表画素行 {
        横: 行.try_parse等号で結ばれた語("横")?,
        縦: 行.try_parse等号で結ばれた語("縦")?,
        期待: [行.try_parse等号で結ばれた語("期待赤")?, 行.try_parse等号で結ばれた語("期待緑")?, 行.try_parse等号で結ばれた語("期待青")?],
        実測: [行.try_parse等号で結ばれた語("実測赤")?, 行.try_parse等号で結ばれた語("実測緑")?, 行.try_parse等号で結ばれた語("実測青")?],
    })
}
