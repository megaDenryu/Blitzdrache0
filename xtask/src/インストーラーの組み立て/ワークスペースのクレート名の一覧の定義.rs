//! ワークスペースのクレート名の一覧: クレートの置き場の下の各クレートの宣言が名乗るパッケージ名の集合。
//!
//! ライセンス表示の作り手が、cargo-about の「ライセンスを決められない」警告から、Blitzdrache0 自身のクレートを除くのに使う。
//! ワークスペースのクレートの多くは license も publish = false も書いておらず、cargo-about はそれらにも警告を出す。
//! 自身のクレートは第三者でないため表示に要らない一方、第三者のクレートの警告は1件でも失敗にしたい。2つを名前で分けるためにこの一覧を持つ。

use std::collections::BTreeSet;

use super::インストーラーの組み立てのエラーの定義::インストーラーの組み立てのエラー;
use super::リポジトリルートの定義::リポジトリルート;
use crate::conform::cargo_toml_parse::{クレート名を取り出す, パッケージ宣言のファイル名};

pub(super) struct ワークスペースのクレート名の一覧(BTreeSet<String>);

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
            名前の集合.extend(クレート名を取り出す(&内容));
        }
        Ok(Self(名前の集合))
    }

    pub(super) fn 含むか(&self, クレート名: &str) -> bool {
        self.0.contains(クレート名)
    }

    /// 試験が、ディスクを読まずに一覧を用意するための作り方。
    #[cfg(test)]
    pub(super) fn 試験のために名前から作る(名前の一覧: &[&str]) -> Self {
        Self(名前の一覧.iter().map(|名前| 名前.to_string()).collect())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::ワークスペースのクレート名の一覧;
    use crate::conform::cargo_toml_parse::パッケージ宣言のファイル名;
    use crate::インストーラーの組み立て::リポジトリルートの定義::リポジトリルート;

    /// 宣言を持つクレート alpha と、宣言の無いフォルダ empty を、クレートの置き場に並べた使い捨ての根を作る。
    fn 使い捨ての根を作る() -> リポジトリルート {
        let パス = std::env::temp_dir().join(format!("blitzdrache0-ワークスペースのクレート名の検査-{}", std::process::id()));
        let ルート = リポジトリルート::試験のために絶対パスから作る(パス);
        let alpha = ルート.クレートの置き場().join("alpha");
        std::fs::create_dir_all(&alpha).unwrap();
        std::fs::create_dir_all(ルート.クレートの置き場().join("empty")).unwrap();
        std::fs::write(alpha.join(パッケージ宣言のファイル名), "[package]\nname = \"alpha_crate\"\n").unwrap();
        ルート
    }

    #[test]
    fn 置き場の宣言が名乗るパッケージ名だけを含む() {
        let 一覧 = ワークスペースのクレート名の一覧::置き場から読む(&使い捨ての根を作る()).unwrap();
        assert!(一覧.含むか("alpha_crate"));
        assert!(!一覧.含むか("alpha"));
        assert!(!一覧.含むか("empty"));
        assert!(!一覧.含むか("foo"));
    }

    #[test]
    fn クレートの置き場が無ければ読めなかった失敗にする() {
        let パス = std::env::temp_dir().join(format!("blitzdrache0-置き場の無い根-{}", std::process::id()));
        assert!(ワークスペースのクレート名の一覧::置き場から読む(&リポジトリルート::試験のために絶対パスから作る(パス)).is_err());
    }
}
