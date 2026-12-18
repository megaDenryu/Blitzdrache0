//! @purpose ワークスペースのクレート名Set: クレートフォルダーの下の各クレートの宣言が名乗るパッケージ名の集合。
//!
//! ライセンス表示の作り手が、cargo-about の「ライセンスを決められない」警告から、Blitzdrache0 自身のクレートを除くのに使う。
//! ワークスペースのクレートの多くは license も publish = false も書いておらず、cargo-about はそれらにも警告を出す。
//! 自身のクレートは第三者でないため表示に要らない一方、第三者のクレートの警告は1件でも失敗にしたい。2つを名前で分けるためにこの一覧を持つ。

use std::collections::BTreeSet;

use blitz_file::ディレクトリの中の項目;

use super::インストーラーの組み立てerror::インストーラーの組み立てError;
use super::パッケージ名def::パッケージ名;
use super::リポジトリルートdef::リポジトリルート;
use crate::conform::cargo設定ファイルの解析::クレート名を取り出す;
use crate::リポジトリのパス::パッケージのパス;

pub(crate) struct ワークスペースのクレート名Set(BTreeSet<パッケージ名>);

impl ワークスペースのクレート名Set {
    /// @contract クレートフォルダーの直下のフォルダごとに、パッケージの宣言を読んでパッケージ名を集める。宣言の無いフォルダと名前を読めない宣言は数えない。
    /// 数えなかったクレートの警告は第三者のものとして失敗になるため、黙って表示から抜けることは無い。
    pub(super) fn try_フォルダーから読む(ルート: &リポジトリルート) -> Result<Self, インストーラーの組み立てError> {
        let フォルダー = ルート.クレートフォルダー();
        let 読めなかった = |パス: String| move |誤り| インストーラーの組み立てError::ワークスペースのクレートを読めなかった { パス, 誤り };
        let mut 名前の集合 = BTreeSet::new();
        for 項目 in フォルダー.try_中身を並べる().map_err(読めなかった(フォルダー.to_string()))? {
            let ディレクトリの中の項目::ディレクトリ(パッケージ) = 項目 else {
                continue;
            };
            let 宣言 = パッケージのパス::ルートから組み立てる(パッケージ).パッケージ宣言().clone();
            if !宣言.在るか() {
                continue;
            }
            let 内容 = 宣言.try_read文字列().map_err(読めなかった(宣言.to_string()))?;
            if let Some(名前) = クレート名を取り出す(&内容) {
                名前の集合.insert(パッケージ名::try_new(名前)?);
            }
        }
        Ok(Self(名前の集合))
    }

    pub(super) fn 含むか(&self, 名前: &パッケージ名) -> bool {
        self.0.contains(名前)
    }

    /// @purpose テストが、ディスクを読まずに一覧を用意するための作り方。
    #[cfg(test)]
    pub(crate) fn from名前(名前の一覧: &[&'static str]) -> Self {
        Self(名前の一覧.iter().copied().map(パッケージ名::from定数).collect())
    }
}
