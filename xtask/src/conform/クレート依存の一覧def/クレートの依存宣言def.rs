// @explain クレートの依存宣言は、宣言元のファイルと、クレート名と通常の依存を所有する。
use std::path::{Path, PathBuf};

use super::クレート名def::クレート名;
use super::宣言の解析;

pub(super) struct クレートの依存宣言 {
    名前: クレート名,
    パス: PathBuf,
    依存一覧: Vec<クレート名>,
    featureで開く依存list: Vec<クレート名>,
}

impl クレートの依存宣言 {
    pub(super) fn try_パッケージ宣言から読む(パス: &Path, 内容: &str) -> Result<Self, String> {
        if パス.parent().is_none() {
            return Err("パッケージ宣言のパスから置き場所を求められない".to_string());
        }
        let (名前, 依存一覧, featureで開く依存list) = 宣言の解析::try_名前と依存を取り出す(内容)?;
        Ok(Self {
            名前: クレート名::from宣言の名前(&名前),
            パス: パス.to_path_buf(),
            依存一覧: 依存一覧.iter().map(|名前| クレート名::from宣言の名前(名前)).collect(),
            featureで開く依存list: featureで開く依存list.iter().map(|名前| クレート名::from宣言の名前(名前)).collect(),
        })
    }

    pub(super) fn 名前(&self) -> &クレート名 {
        &self.名前
    }

    pub(super) fn パス(&self) -> &Path {
        &self.パス
    }

    pub(super) fn 依存一覧(&self) -> &[クレート名] {
        &self.依存一覧
    }

    /// @explain 宣言した通常の依存のうち、`optional = true` で feature によって開くものを除いたもの。
    pub(super) fn iter_featureなしの依存list(&self) -> impl Iterator<Item = &クレート名> {
        self.依存一覧.iter().filter(|依存| !self.featureで開く依存list.contains(依存))
    }
}
