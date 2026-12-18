//! @explain クレート依存の一覧: ワークスペース内のパッケージ宣言から読んだクレート名と通常の依存の表と、解析の違反を持つ値。
//! 循環を打ち切って、あるクレートから別のクレートへの依存経路を探し、あるクレートから辿れるワークスペース内のクレートを集める。
//! 一覧は開発用と組み立て用の依存を載せない。探索は外部クレートを経由せず、指定した終点だけは外部でも探す。
//! エディターのコアの描画依存の検査と、エディターがリポジトリを読まないことの検査が使う。

#[path = "クレート依存の一覧def/宣言の解析.rs"]
mod 宣言の解析;

#[path = "クレート依存の一覧def/クレートの依存宣言def.rs"]
mod クレートの依存宣言def;
#[path = "クレート依存の一覧def/クレート名def.rs"]
mod クレート名def;
#[path = "クレート依存の一覧def/起点からの依存経路def.rs"]
mod 起点からの依存経路def;
use クレートの依存宣言def::クレートの依存宣言;
pub(super) use クレート名def::クレート名;
use 起点からの依存経路def::起点からの依存経路;

use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};
use std::path::Path;

use blitz_file::絶対ファイルパス;

use super::error::規約検査Error;
use super::violation::違反;
use super::リポジトリの中のソースの読み手def::リポジトリの中のソースの読み手;
use super::依存の白リスト;

pub(crate) struct クレート依存の一覧 {
    宣言一覧: BTreeMap<クレート名, クレートの依存宣言>,
    解析の違反一覧: Vec<違反>,
    宣言の件数: usize,
}

impl クレート依存の一覧 {
    pub(crate) const fn new() -> Self {
        Self {
            宣言一覧: BTreeMap::new(),
            解析の違反一覧: Vec::new(),
            宣言の件数: 0,
        }
    }

    /// @explain クレートディレクトリとツールの入口のパッケージ宣言を全部読む。読めない宣言と解析できない宣言は、解析の違反として持つ。
    pub(super) fn try_ワークスペースから読む(読み手: &リポジトリの中のソースの読み手) -> Result<Self, 規約検査Error> {
        Ok(Self::from宣言の一覧(読み手, 依存の白リスト::try_パッケージ宣言の一覧を集める(読み手)?))
    }

    /// @explain 宣言を1つずつ読む。宣言の表記(違反が指す場所と、クレートのディレクトリの求め方)は読み手が作る。
    pub(super) fn from宣言の一覧(読み手: &リポジトリの中のソースの読み手, 宣言一覧: Vec<絶対ファイルパス>) -> Self {
        let mut 一覧 = Self::new();
        for 宣言 in 宣言一覧 {
            let 表記 = 読み手.表記(&宣言);
            match 宣言.try_read文字列() {
                Ok(内容) => 一覧.宣言を足す(&表記, &内容),
                Err(誤り) => 一覧.読めなかった宣言を足す(&表記, 誤り),
            }
        }
        一覧
    }

    pub(crate) fn 宣言を足す(&mut self, パス: &Path, 内容: &str) {
        self.宣言の件数 += 1;
        match クレートの依存宣言::try_パッケージ宣言から読む(パス, 内容) {
            Ok(宣言) => match self.宣言一覧.entry(宣言.名前().clone()) {
                Entry::Occupied(登録済み) => self.解析の違反一覧.push(違反::ファイル単位(パス.to_path_buf(), format!("クレート名が重複している: {}", 登録済み.key()))),
                Entry::Vacant(登録先) => {
                    登録先.insert(宣言);
                }
            },
            Err(説明) => self.解析の違反一覧.push(違反::ファイル単位(パス.to_path_buf(), format!("クレート依存の一覧がパッケージ宣言を解析できない: {説明}"))),
        }
    }

    pub(super) fn 読めなかった宣言を足す(&mut self, パス: &Path, 誤り: std::io::Error) {
        self.宣言の件数 += 1;
        self.解析の違反一覧.push(違反::ファイル単位(パス.to_path_buf(), format!("クレート依存の一覧がパッケージ宣言を読めない: {誤り}")));
    }

    pub(super) fn 宣言のパス(&self, 名前: &クレート名) -> Option<&Path> {
        self.宣言一覧.get(名前).map(クレートの依存宣言::パス)
    }

    /// @explain 宣言した通常の依存(開発用と組み立て用を除く)。宣言が無いか解析できなかったクレートには None を返す。
    pub(super) fn 直接の依存(&self, 名前: &クレート名) -> Option<&[クレート名]> {
        self.宣言一覧.get(名前).map(クレートの依存宣言::依存一覧)
    }

    pub(super) const fn 宣言の件数(&self) -> usize {
        self.宣言の件数
    }

    pub(super) fn 解析の違反一覧(self) -> Vec<違反> {
        self.解析の違反一覧
    }

    pub(super) fn 起点から辿る(&self, 起点: &クレート名) -> 起点からの依存経路<'_> {
        起点からの依存経路::起点を指定する(self, 起点)
    }
    /// @explain 起点と、起点から通常の依存で辿れるワークスペース内のクレートの名前を集める。起点の宣言が無ければ空を返す。
    pub(super) fn 辿れるクレートを集める(&self, 起点: &クレート名) -> BTreeSet<クレート名> {
        self.辿る(起点, true)
    }

    /// @explain 起点と、起点から feature を付けずに辿れるワークスペース内のクレートの名前を集める。`optional = true` の依存は辿らない。起点の宣言が無ければ空を返す。
    pub(super) fn featureなしで辿れるクレートを集める(&self, 起点: &クレート名) -> BTreeSet<クレート名> {
        self.辿る(起点, false)
    }

    fn 辿る(&self, 起点: &クレート名, featureで開く依存を辿るか: bool) -> BTreeSet<クレート名> {
        let mut 辿れるクレート = BTreeSet::new();
        let mut 待つクレート = vec![起点.clone()];
        while let Some(現在) = 待つクレート.pop() {
            let Some(宣言) = self.宣言一覧.get(&現在) else { continue };
            if 辿れるクレート.insert(現在) {
                if featureで開く依存を辿るか {
                    待つクレート.extend(宣言.依存一覧().iter().cloned());
                } else {
                    待つクレート.extend(宣言.iter_featureなしの依存list().cloned());
                }
            }
        }
        辿れるクレート
    }
}
