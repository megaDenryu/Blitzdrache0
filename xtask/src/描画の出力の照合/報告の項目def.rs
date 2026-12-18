//! @explain @purpose 報告の項目: 検収の入口が標準出力か標準エラーへ書いた `[xtask]` で始まる行を、読点で区切った1片。
//!
//! 行を丸ごとでなく読点で区切った片で持つのは、sky-lut の成功の行のように、毎回変わる GPU の時間と変わらない値を
//! 1行に並べる報告があるためである。行のまま持つと、毎回変わる時間のために行ごと2回の実行で食い違って外れ、
//! 同じ行にある変わらない値を照合できない。
//! `[xtask]` で始まる行に限るのは、cargo の進行の表示と生成器の行(焼き直さずに残したかどうか)が、描画の結果と無関係に
//! 前の実行の残り具合で変わるためである。

use std::collections::BTreeSet;

use crate::報告の見出しdef::報告の見出し;

const 報告の行の見出し: 報告の見出し = 報告の見出し::from定数("[xtask]");
const 項目の区切り: char = '、';

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 報告の項目(String);

impl 報告の項目 {
    // @explain 入口の出力の文字列から、見出しで始まる行を読点で区切った片を全部抜き出す。空の片は項目にしない。
    pub(crate) fn 出力の文字列から抜き出す(出力: &str) -> BTreeSet<Self> {
        出力
            .lines()
            .filter(|行| 報告の行の見出し.行の始まりか(行))
            .flat_map(|行| 行.split(項目の区切り))
            .map(str::trim)
            .filter(|片| !片.is_empty())
            .map(|片| Self(片.to_string()))
            .collect()
    }

    // @contract 基準の表のファイルの1行から戻す。空の文字列は項目でないため無いことを返し、読む側が書式の破れにする。
    pub(super) fn from表の文字列(文字列: &str) -> Option<Self> {
        let 片 = 文字列.trim();
        (!片.is_empty()).then(|| Self(片.to_string()))
    }

    pub(crate) fn 文字列(&self) -> &str {
        &self.0
    }
}
