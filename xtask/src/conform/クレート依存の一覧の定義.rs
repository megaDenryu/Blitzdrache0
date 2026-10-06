//! クレート依存の一覧: ワークスペース内のパッケージ宣言から読んだクレート名と通常の依存の表と、解析の違反を持つ値。
//! 循環を打ち切って、あるクレートから別のクレートへの依存経路を探し、あるクレートから辿れるワークスペース内のクレートを集める。
//! 外部クレートの依存・開発用と組み立て用の依存は表に載せない。エディターのコアの描画依存の検査と、エディターがリポジトリを読まないことの検査が使う。

#[path = "クレート依存の一覧の定義/宣言の解析.rs"]
mod 宣言の解析;

use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};
use std::path::{Path, PathBuf};

use super::dependency_whitelist;
use super::error::規約検査の破れ;
use super::violation::違反;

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

    /// クレートの置き場とツールの入口のパッケージ宣言を全部読む。読めない宣言と解析できない宣言は、解析の違反として持つ。
    pub(super) fn ワークスペースから読む() -> Result<Self, 規約検査の破れ> {
        let mut 一覧 = Self::生成する();
        for パス in dependency_whitelist::パッケージ宣言のパス一覧を集める()? {
            match std::fs::read_to_string(&パス) {
                Ok(内容) => 一覧.宣言を足す(&パス, &内容),
                Err(誤り) => 一覧.読めなかった宣言を足す(&パス, 誤り),
            }
        }
        Ok(一覧)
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
            Err(説明) => self.解析の違反一覧.push(違反::ファイル単位(パス.to_path_buf(), format!("クレート依存の一覧がパッケージ宣言を解析できない: {説明}"))),
        }
    }

    pub(super) fn 読めなかった宣言を足す(&mut self, パス: &Path, 誤り: std::io::Error) {
        self.宣言の件数 += 1;
        self.解析の違反一覧.push(違反::ファイル単位(パス.to_path_buf(), format!("クレート依存の一覧がパッケージ宣言を読めない: {誤り}")));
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

    pub(super) fn 依存経路を探す(&self, 起点: &str, 終点: &str) -> Option<Vec<String>> {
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

    /// 起点と、起点から通常の依存で辿れるワークスペース内のクレートの名前を集める。起点の宣言が無ければ空を返す。
    pub(super) fn 辿れるクレートを集める(&self, 起点: &str) -> BTreeSet<String> {
        let mut 辿れるクレート = BTreeSet::new();
        let mut 待つクレート = vec![起点.to_string()];
        while let Some(現在) = 待つクレート.pop() {
            let Some((_, 依存一覧)) = self.宣言一覧.get(&現在) else { continue };
            if 辿れるクレート.insert(現在) {
                待つクレート.extend(依存一覧.iter().cloned());
            }
        }
        辿れるクレート
    }
}
