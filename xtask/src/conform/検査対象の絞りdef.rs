//! @explain @contract @purpose @external 検査対象の絞りとは、ファイル単位の検査に渡す対象を、全部にするか、指定した参照から先端までに変えたファイルだけにするかの区別のことである。
//!
//! 絞るのは、原文1ファイルだけで答えが出るファイル単位の検査だけである。複数のファイルを横断する検査・設計オントロジー・ドキュメントの検査・エディターの検査は、全体を見ないと答えが出ないため、絞りに関わらず全部を見る。
//! 変えたファイルは `git diff --name-only --diff-filter=AMR <参照>...HEAD` で得る(足された・変わった・名前を変えたファイル。消えたファイルは含まない)。走査した対象の一覧に無いものは、検査の側が走査の一覧から回すので、ここでは交わらせない。

use std::collections::HashSet;
use std::path::Path;

use super::error::規約検査Error;
use super::変えたファイルの取得::try_変えたファイルを集める;
use super::走査した原文の一覧::斜線で揃えたパス;
use crate::リポジトリのパス::リポジトリの中のパス;

pub(crate) const 変えたファイルだけを指定する引数: &str = "--changed-since";

pub enum 検査対象の絞り {
    全部,
    変えたファイルだけ(HashSet<斜線で揃えたパス>),
}

impl 検査対象の絞り {
    /// @explain `conform` の引数から絞りを読む。`--changed-since <参照>` が無ければ全部である。付いていれば、参照から先端までに変えたファイルを git に問い合わせて集める。
    pub fn try_from引数(引数一覧: &[String], リポジトリ: &リポジトリの中のパス) -> Result<Self, 規約検査Error> {
        let mut 残り = 引数一覧.iter();
        while let Some(引数) = 残り.next() {
            if 引数 == 変えたファイルだけを指定する引数 {
                let 参照 = 残り.next().ok_or(規約検査Error::絞りの指定に値が無い {
                    引数: 変えたファイルだけを指定する引数
                })?;
                return Ok(Self::変えたファイルだけ(try_変えたファイルを集める(リポジトリ, 参照)?));
            }
        }
        Ok(Self::全部)
    }

    pub fn 変えたファイルだけか(&self) -> bool {
        matches!(self, Self::変えたファイルだけ(_))
    }

    /// @explain そのパスをファイル単位の検査に渡すか。全部なら常に渡し、変えたファイルだけなら変えたファイルのときだけ渡す。
    pub fn 対象に含むか(&self, パス: &Path) -> bool {
        match self {
            Self::全部 => true,
            Self::変えたファイルだけ(変えたファイル) => 変えたファイル.contains(&斜線で揃えたパス::fromパス(パス)),
        }
    }
}
