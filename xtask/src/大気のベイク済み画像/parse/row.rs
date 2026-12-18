//! @explain @purpose @coupled @contract 平面のベイク済み画像の報告の行の形と、1行ぶんの読み取り。担当するのは「blitz_appが出す行の項目名と型の対応を持ち、
//! 報告の1行から対応する行の値を組む」ことである。
//!
//! 行の形をここが単独で持つのは、これがblitz_appとxtaskの間の機械可読な契約そのものだからである。
//! 報告側へ項目を足すときに直す場所が1つになり、全文の走査(`parse`)は行の中身を知らずに振り分けだけを行う。
//! 空中遠近ボリュームの行は成分の意味が違うため`空中透視の行`が持つ。
//!
//! `検証行`の`状況`が「有効」以外のとき、層が機材に無く、`件数`が0であることは保証にならない。

use crate::acceptance::{報告の行, 検収Error};
use crate::報告の見出しdef::報告の見出し;

pub struct 検証行 {
    pub 状況: String, // blitz_appが出す状況の語
    pub 件数: usize,
}

pub struct 再現性行 {
    pub 透過率の不一致: usize,
    pub 多重散乱の不一致: usize,
    pub スカイビューの不一致: usize,
    pub 空中遠近の不一致: usize,
}

pub struct 統計行 {
    pub 見出し: 報告の見出し,
    pub テクセル数: usize,
    pub 非有限: usize,
    pub 負: usize,
    pub 一超え: usize,
    pub 予約が非零: usize,
    pub 最大: f64,
}

pub struct 代表行 {
    pub 見出し: 報告の見出し,
    pub 横: u32,
    pub 縦: u32,
    pub 期待: [f64; 3],
    pub 実測: [f64; 3],
}

pub(super) fn try_検証を読む(行: &報告の行) -> Result<検証行, 検収Error> {
    Ok(検証行 {
        状況: 行.try_等号で結ばれた文字列("状況")?,
        件数: 行.try_parse等号で結ばれた語("件数")?,
    })
}

pub(super) fn try_再現性を読む(行: &報告の行) -> Result<再現性行, 検収Error> {
    Ok(再現性行 {
        透過率の不一致: 行.try_parse等号で結ばれた語("透過率の不一致")?,
        多重散乱の不一致: 行.try_parse等号で結ばれた語("多重散乱の不一致")?,
        スカイビューの不一致: 行.try_parse等号で結ばれた語("スカイビューの不一致")?,
        空中遠近の不一致: 行.try_parse等号で結ばれた語("空中遠近の不一致")?,
    })
}

pub(super) fn try_統計を読む(行: &報告の行, 見出し: &報告の見出し) -> Result<統計行, 検収Error> {
    Ok(統計行 {
        見出し: 見出し.clone(),
        テクセル数: 行.try_parse等号で結ばれた語("テクセル数")?,
        非有限: 行.try_parse等号で結ばれた語("非有限")?,
        負: 行.try_parse等号で結ばれた語("負")?,
        一超え: 行.try_parse等号で結ばれた語("一超え")?,
        予約が非零: 行.try_parse等号で結ばれた語("予約が非零")?,
        最大: 行.try_parse等号で結ばれた語("最大")?,
    })
}

pub(super) fn try_代表を読む(行: &報告の行, 見出し: &報告の見出し) -> Result<代表行, 検収Error> {
    Ok(代表行 {
        見出し: 見出し.clone(),
        横: 行.try_parse等号で結ばれた語("横")?,
        縦: 行.try_parse等号で結ばれた語("縦")?,
        期待: [行.try_parse等号で結ばれた語("期待赤")?, 行.try_parse等号で結ばれた語("期待緑")?, 行.try_parse等号で結ばれた語("期待青")?],
        実測: [行.try_parse等号で結ばれた語("実測赤")?, 行.try_parse等号で結ばれた語("実測緑")?, 行.try_parse等号で結ばれた語("実測青")?],
    })
}
