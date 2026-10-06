//! 報告の項目: 検収の入口が標準出力か標準エラーへ書いた `[xtask]` で始まる行を、読点で区切った1片。
//!
//! 行を丸ごとでなく読点で区切った片で持つのは、sky-lut の成功の行のように、焼き上げのパスの本数と GPU の時間を
//! 1行に並べる報告があるためである。行のまま持つと、毎回変わる時間のために行ごと2回の実行で食い違って外れ、
//! 同じ行にある焼き上げのパスの本数を照合できない。
//! `[xtask]` で始まる行に限るのは、cargo の進行の表示と生成器の行(据え置いたかどうか)が、描画の結果と無関係に
//! 前の実行の残り具合で変わるためである。

use std::collections::BTreeSet;

use crate::report_heading::報告の見出し;

const 報告の行の見出し: 報告の見出し = 報告の見出し::定数から生成する("[xtask]");
const 項目の区切り: char = '、';

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct 報告の項目(String);

impl 報告の項目 {
    // 入口の出力の文字列から、見出しで始まる行を読点で区切った片を全部抜き出す。空の片は項目にしない。
    pub(super) fn 出力の文字列から抜き出す(出力: &str) -> BTreeSet<Self> {
        出力
            .lines()
            .filter(|行| 報告の行の見出し.行の始まりか(行))
            .flat_map(|行| 行.split(項目の区切り))
            .map(str::trim)
            .filter(|片| !片.is_empty())
            .map(|片| Self(片.to_string()))
            .collect()
    }

    // 基準の表のファイルの1行から戻す。空の文字列は項目でないため無いことを返し、読む側が書式の破れにする。
    pub(super) fn 表の文字列から復元する(文字列: &str) -> Option<Self> {
        let 片 = 文字列.trim();
        (!片.is_empty()).then(|| Self(片.to_string()))
    }

    pub(super) fn 文字列(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::報告の項目;

    #[test]
    fn 見出しで始まる行だけを読点で区切って抜き出す() {
        let 出力 = "[compile_assets] 焼き直したチャンク数=0\n[xtask] sky-lut成功: 生成パス4本、計器は0.13ms\n   Compiling blitz_app\n";
        let 項目: Vec<String> = 報告の項目::出力の文字列から抜き出す(出力).into_iter().map(|項目| 項目.文字列().to_string()).collect();
        assert_eq!(項目, vec!["[xtask] sky-lut成功: 生成パス4本".to_string(), "計器は0.13ms".to_string()]);
    }

    #[test]
    fn 空の文字列は表から戻さない() {
        assert!(報告の項目::表の文字列から復元する("  ").is_none());
    }
}
