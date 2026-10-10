//! ワークスペースのクレート名の一覧: クレートの置き場の下の各クレートの宣言が名乗るパッケージ名の集合。
//!
//! ライセンス表示の作り手が、cargo-about の「ライセンスを決められない」警告から、Blitzdrache0 自身のクレートを除くのに使う。
//! ワークスペースのクレートの多くは license も publish = false も書いておらず、cargo-about はそれらにも警告を出す。
//! 自身のクレートは第三者でないため表示に要らない一方、第三者のクレートの警告は1件でも失敗にしたい。2つを名前で分けるためにこの一覧を持つ。

use std::collections::BTreeSet;

use blitz_file::ディレクトリの中の項目;

use super::インストーラーの組み立てのエラーの定義::インストーラーの組み立てError;
use super::パッケージ名の定義::パッケージ名;
use super::リポジトリルートの定義::リポジトリルート;
use crate::conform::cargo_toml_parse::クレート名を取り出す;
use crate::リポジトリのパス::パッケージのパス;

pub(super) struct ワークスペースのクレート名Set(BTreeSet<パッケージ名>);

impl ワークスペースのクレート名Set {
    /// クレートの置き場の直下のフォルダごとに、パッケージの宣言を読んでパッケージ名を集める。宣言の無いフォルダと名前を読めない宣言は数えない。
    /// 数えなかったクレートの警告は第三者のものとして失敗になるため、黙って表示から抜けることは無い。
    pub(super) fn try_置き場から読む(ルート: &リポジトリルート) -> Result<Self, インストーラーの組み立てError> {
        let 置き場 = ルート.クレートの置き場();
        let 読めなかった = |パス: String| move |誤り| インストーラーの組み立てError::ワークスペースのクレートを読めなかった { パス, 誤り };
        let mut 名前の集合 = BTreeSet::new();
        for 項目 in 置き場.try_中身を並べる().map_err(読めなかった(置き場.to_string()))? {
            let ディレクトリの中の項目::ディレクトリ(パッケージ) = 項目 else {
                continue;
            };
            let 宣言 = パッケージのパス::ルートから組み立てる(パッケージ).パッケージ宣言().clone();
            if !宣言.在るか() {
                continue;
            }
            let 内容 = 宣言.try_文字列として読む().map_err(読めなかった(宣言.to_string()))?;
            if let Some(名前) = クレート名を取り出す(&内容) {
                名前の集合.insert(パッケージ名::try_new(名前)?);
            }
        }
        Ok(Self(名前の集合))
    }

    pub(super) fn 含むか(&self, 名前: &パッケージ名) -> bool {
        self.0.contains(名前)
    }

    /// 試験が、ディスクを読まずに一覧を用意するための作り方。
    #[cfg(test)]
    pub(super) fn from名前(名前の一覧: &[&'static str]) -> Self {
        Self(名前の一覧.iter().copied().map(パッケージ名::from定数).collect())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use blitz_file::{ディレクトリ名, 相対ディレクトリパス};

    use super::ワークスペースのクレート名Set;
    use crate::インストーラーの組み立て::パッケージ名の定義::パッケージ名;
    use crate::インストーラーの組み立て::リポジトリルートの定義::リポジトリルート;
    use crate::リポジトリのパス::パッケージのパス;
    use crate::試験の一時ディレクトリの定義::試験の一時ディレクトリ;

    fn 名前(文字列: &'static str) -> パッケージ名 {
        パッケージ名::from定数(文字列)
    }

    #[test]
    fn 置き場の宣言が名乗るパッケージ名だけを含む() {
        let 一時 = 試験の一時ディレクトリ::try_new().unwrap();
        let ルート = リポジトリルート::from絶対パス(一時.外部の道具へ渡すパス());
        let 子 = |名前| ルート.クレートの置き場().相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(ディレクトリ名::new(名前)));
        子("empty").try_ディレクトリを作る().unwrap();
        let alpha = パッケージのパス::ルートから組み立てる(子("alpha"));
        alpha.パッケージ宣言().try_親のディレクトリを作って一時ファイル経由で書き込む(b"[package]\nname = \"alpha_crate\"\n").unwrap();
        let 一覧 = ワークスペースのクレート名Set::try_置き場から読む(&ルート).unwrap();
        assert!(一覧.含むか(&名前("alpha_crate")));
        assert!(!一覧.含むか(&名前("alpha")));
        assert!(!一覧.含むか(&名前("empty")));
        assert!(!一覧.含むか(&名前("foo")));
    }

    #[test]
    fn クレートの置き場が無ければ読めなかった失敗にする() {
        let 一時 = 試験の一時ディレクトリ::try_new().unwrap();
        assert!(ワークスペースのクレート名Set::try_置き場から読む(&リポジトリルート::from絶対パス(一時.外部の道具へ渡すパス())).is_err());
    }
}
