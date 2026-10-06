//! この一覧は、宣言の解析結果と解析の違反を持ち、循環を打ち切って依存経路を探す。

#[path = "クレート依存の一覧の定義/宣言の解析.rs"]
mod 宣言の解析;

use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};
use std::path::{Path, PathBuf};

use super::super::violation::違反;

pub(super) struct クレート依存の一覧 {
    宣言一覧: BTreeMap<String, (PathBuf, Vec<String>)>,
    解析の違反一覧: Vec<違反>,
    宣言の件数: usize,
}

impl クレート依存の一覧 {
    pub(super) const fn 生成する() -> Self {
        Self {
            宣言一覧: BTreeMap::new(),
            解析の違反一覧: Vec::new(),
            宣言の件数: 0,
        }
    }

    pub(super) fn 宣言を足す(&mut self, パス: &Path, 内容: &str) {
        self.宣言の件数 += 1;
        match 宣言の解析::名前と依存を取り出す(内容) {
            Ok((名前, 依存一覧)) => match self.宣言一覧.entry(名前) {
                Entry::Occupied(登録済み) => self.解析の違反一覧.push(違反::ファイル単位(パス.to_path_buf(), format!("クレート名が重複している: {}", 登録済み.key()))),
                Entry::Vacant(登録先) => {
                    登録先.insert((パス.to_path_buf(), 依存一覧));
                }
            },
            Err(説明) => self.解析の違反一覧.push(違反::ファイル単位(パス.to_path_buf(), format!("描画依存の検査がパッケージ宣言を解析できない: {説明}"))),
        }
    }

    pub(super) fn 読めなかった宣言を足す(&mut self, パス: &Path, 誤り: std::io::Error) {
        self.宣言の件数 += 1;
        self.解析の違反一覧.push(違反::ファイル単位(パス.to_path_buf(), format!("描画依存の検査がパッケージ宣言を読めない: {誤り}")));
    }

    pub(super) fn 宣言のパス(&self, 名前: &str) -> Option<&Path> {
        self.宣言一覧.get(名前).map(|(パス, _)| パス.as_path())
    }

    pub(super) const fn 宣言の件数(&self) -> usize {
        self.宣言の件数
    }

    pub(super) fn 解析の違反一覧(self) -> Vec<違反> {
        self.解析の違反一覧
    }

    pub(super) fn 依存経路を探す(&self, 起点: &str) -> Option<Vec<String>> {
        let 終点 = super::禁じる描画クレート;
        let mut 待つ経路 = vec![vec![起点.to_string()]];
        let mut 調べたクレート = BTreeSet::new();
        while let Some(経路) = 待つ経路.pop() {
            let Some(現在) = 経路.last() else { continue };
            if 現在 == 終点 {
                return Some(経路);
            }
            if !調べたクレート.insert(現在.clone()) {
                continue;
            }
            if let Some((_, 依存一覧)) = self.宣言一覧.get(現在) {
                for 依存 in 依存一覧 {
                    if 依存 == 終点 || self.宣言一覧.contains_key(依存) {
                        let mut 次の経路 = 経路.clone();
                        次の経路.push(依存.clone());
                        待つ経路.push(次の経路);
                    }
                }
            }
        }
        None
    }
}
