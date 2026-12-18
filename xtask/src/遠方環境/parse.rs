//! @explain @purpose @coupled @contract 遠方環境報告の全文から、判定に要る行だけを取り出す工程。受け取るのは終了時報告、返すのは行の値を組んだ報告である。
//!
//! 行の形をここが単独で持つのは、これがblitz_appとxtaskの間の機械可読な契約そのものだからである。
//! 報告側へ項目を足すときに直す場所が1つになる。語の並びに依存せず鍵で参照するのは、報告へ項目を足したときに読み取り側が壊れないようにするためである。行の値の取り出しは`報告の行`が持つ。

use crate::acceptance::{報告の行, 検収Error, 終了時報告};
use crate::報告の見出しdef::報告の見出し;

pub(super) struct 鍵行 {
    pub(super) 条件: String,
    pub(super) 指示: String,
}

pub(super) struct 代表行 {
    pub(super) 層: u32,
    pub(super) 横: u32,
    pub(super) 縦: u32,
    pub(super) 期待: [f64; 3],
    pub(super) 実測: [f64; 3],
}

pub(super) struct 報告 {
    pub(super) 検証の状況: String,
    pub(super) 検証件数: usize,
    pub(super) 円盤対照の不一致: usize,
    pub(super) テクセル数: usize,
    pub(super) 非有限: usize,
    pub(super) 負: usize,
    pub(super) 予約が非零: usize,
    pub(super) 面境界の最大相対差: f64,
    pub(super) 鍵一覧: Vec<鍵行>,
    pub(super) 代表一覧: Vec<代表行>,
}

const 鍵の見出し: 報告の見出し = 報告の見出し::from定数("遠方環境鍵");
const 検証層の見出し: 報告の見出し = 報告の見出し::from定数("検証層");
const 円盤対照の見出し: 報告の見出し = 報告の見出し::from定数("遠方環境円盤対照");
const 統計の見出し: 報告の見出し = 報告の見出し::from定数("遠方環境統計");
const 面境界の見出し: 報告の見出し = 報告の見出し::from定数("遠方環境面境界");
const 代表の見出し: 報告の見出し = 報告の見出し::from定数("遠方環境代表");

pub(super) fn try_報告を取り出す(終了時の報告: &終了時報告) -> Result<報告, 検収Error> {
    let 検証層 = 終了時の報告.try_見出しの1行(&検証層の見出し)?;
    let 統計 = 終了時の報告.try_見出しの1行(&統計の見出し)?;
    Ok(報告 {
        検証の状況: 検証層.try_等号で結ばれた文字列("状況")?,
        検証件数: 検証層.try_parse等号で結ばれた語("件数")?,
        円盤対照の不一致: 終了時の報告.try_見出しの1行(&円盤対照の見出し)?.try_parse等号で結ばれた語("不一致")?,
        テクセル数: 統計.try_parse等号で結ばれた語("テクセル数")?,
        非有限: 統計.try_parse等号で結ばれた語("非有限")?,
        負: 統計.try_parse等号で結ばれた語("負")?,
        予約が非零: 統計.try_parse等号で結ばれた語("予約が非零")?,
        面境界の最大相対差: 終了時の報告.try_見出しの1行(&面境界の見出し)?.try_parse等号で結ばれた語("最大相対差")?,
        鍵一覧: try_鍵の一覧を読む(終了時の報告)?,
        代表一覧: try_代表の一覧を読む(終了時の報告)?,
    })
}

fn try_鍵の一覧を読む(終了時の報告: &終了時報告) -> Result<Vec<鍵行>, 検収Error> {
    終了時の報告.見出しで始まる行の一覧(&鍵の見出し).iter().map(try_鍵行を読む).collect()
}

fn try_鍵行を読む(行: &報告の行) -> Result<鍵行, 検収Error> {
    Ok(鍵行 {
        条件: 行.try_等号で結ばれた文字列("条件")?,
        指示: 行.try_等号で結ばれた文字列("指示")?,
    })
}

fn try_代表の一覧を読む(終了時の報告: &終了時報告) -> Result<Vec<代表行>, 検収Error> {
    終了時の報告.見出しで始まる行の一覧(&代表の見出し).iter().map(try_代表行を読む).collect()
}

fn try_代表行を読む(行: &報告の行) -> Result<代表行, 検収Error> {
    Ok(代表行 {
        層: 行.try_parse等号で結ばれた語("層")?,
        横: 行.try_parse等号で結ばれた語("横")?,
        縦: 行.try_parse等号で結ばれた語("縦")?,
        期待: [行.try_parse等号で結ばれた語("期待赤")?, 行.try_parse等号で結ばれた語("期待緑")?, 行.try_parse等号で結ばれた語("期待青")?],
        実測: [行.try_parse等号で結ばれた語("実測赤")?, 行.try_parse等号で結ばれた語("実測緑")?, 行.try_parse等号で結ばれた語("実測青")?],
    })
}
