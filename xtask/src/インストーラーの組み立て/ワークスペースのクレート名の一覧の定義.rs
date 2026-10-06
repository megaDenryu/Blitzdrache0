//! ワークスペースのクレート名の一覧: クレートの置き場の下の各クレートの宣言が名乗るパッケージ名の集合。
//!
//! ライセンス表示の作り手が、cargo-about の「ライセンスを決められない」警告から、Blitzdrache0 自身のクレートを除くのに使う。
//! ワークスペースのクレートの多くは license も publish = false も書いておらず、cargo-about はそれらにも警告を出す。
//! 自身のクレートは第三者でないため表示に要らない一方、第三者のクレートの警告は1件でも失敗にしたい。2つを名前で分けるためにこの一覧を持つ。

use std::collections::BTreeSet;

use super::インストーラーの組み立てのエラーの定義::インストーラーの組み立てのエラー;
use super::パッケージ名の定義::パッケージ名;
use super::リポジトリルートの定義::リポジトリルート;
use crate::conform::cargo_toml_parse::{クレート名を取り出す, パッケージ宣言のファイル名};

pub(super) struct ワークスペースのクレート名の一覧(BTreeSet<パッケージ名>);

impl ワークスペースのクレート名の一覧 {
    /// クレートの置き場の直下のフォルダごとに、パッケージの宣言を読んでパッケージ名を集める。宣言の無いフォルダと名前を読めない宣言は数えない。
    /// 数えなかったクレートの警告は第三者のものとして失敗になるため、黙って表示から抜けることは無い。
    pub(super) fn 置き場から読む(ルート: &リポジトリルート) -> Result<Self, インストーラーの組み立てのエラー> {
        let 置き場 = ルート.クレートの置き場();
        let 読めなかった = |パス: &std::path::Path| {
            let パス = パス.to_path_buf();
            move |誤り| インストーラーの組み立てのエラー::ワークスペースのクレートを読めなかった { パス, 誤り }
        };
        let mut 名前の集合 = BTreeSet::new();
        for 項目 in std::fs::read_dir(&置き場).map_err(読めなかった(&置き場))? {
            let 宣言 = 項目.map_err(読めなかった(&置き場))?.path().join(パッケージ宣言のファイル名);
            if !宣言.is_file() {
                continue;
            }
            let 内容 = std::fs::read_to_string(&宣言).map_err(読めなかった(&宣言))?;
            if let Some(名前) = クレート名を取り出す(&内容) {
                名前の集合.insert(パッケージ名::生成する(名前)?);
            }
        }
        Ok(Self(名前の集合))
    }

    pub(super) fn 含むか(&self, 名前: &パッケージ名) -> bool {
        self.0.contains(名前)
    }

    /// 試験が、ディスクを読まずに一覧を用意するための作り方。
    #[cfg(test)]
    pub(super) fn 試験のために名前から作る(名前の一覧: &[&'static str]) -> Self {
        Self(名前の一覧.iter().copied().map(パッケージ名::定数から作る).collect())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::path::PathBuf;

    use super::ワークスペースのクレート名の一覧;
    use crate::conform::cargo_toml_parse::パッケージ宣言のファイル名;
    use crate::インストーラーの組み立て::パッケージ名の定義::パッケージ名;
    use crate::インストーラーの組み立て::リポジトリルートの定義::リポジトリルート;

    /// 試験が一時フォルダの下に作るフォルダ。試験が途中で落ちても、値を捨てるときに消す。
    struct 使い捨てのフォルダ(PathBuf);

    impl Drop for 使い捨てのフォルダ {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn 使い捨てのフォルダを決める(名前: &str) -> 使い捨てのフォルダ {
        使い捨てのフォルダ(std::env::temp_dir().join(format!("blitzdrache0-{名前}-{}", std::process::id())))
    }

    fn 名前(文字列: &'static str) -> パッケージ名 {
        パッケージ名::定数から作る(文字列)
    }

    #[test]
    fn 置き場の宣言が名乗るパッケージ名だけを含む() {
        let フォルダ = 使い捨てのフォルダを決める("ワークスペースのクレート名の検査");
        let ルート = リポジトリルート::試験のために絶対パスから作る(フォルダ.0.clone());
        let alpha = ルート.クレートの置き場().join("alpha");
        std::fs::create_dir_all(&alpha).unwrap();
        std::fs::create_dir_all(ルート.クレートの置き場().join("empty")).unwrap();
        std::fs::write(alpha.join(パッケージ宣言のファイル名), "[package]\nname = \"alpha_crate\"\n").unwrap();
        let 一覧 = ワークスペースのクレート名の一覧::置き場から読む(&ルート).unwrap();
        assert!(一覧.含むか(&名前("alpha_crate")));
        assert!(!一覧.含むか(&名前("alpha")));
        assert!(!一覧.含むか(&名前("empty")));
        assert!(!一覧.含むか(&名前("foo")));
    }

    #[test]
    fn クレートの置き場が無ければ読めなかった失敗にする() {
        let フォルダ = 使い捨てのフォルダを決める("置き場の無いリポジトリルート");
        assert!(ワークスペースのクレート名の一覧::置き場から読む(&リポジトリルート::試験のために絶対パスから作る(フォルダ.0.clone())).is_err());
    }
}
