//! @explain @purpose @see 新しいプロジェクトの雛形: ブリッツランチャーが新しいプロジェクトを作るときに、素材のフォルダー・`.gitattributes`・`.gitignore`・建物と動物の見た目 を書いてから、最後に目印を書く。
//! アセットを大きさにかかわらず Git LFS で管理する決まりを、利用者のプロジェクトで最初のアセットより前に効かせるためである。
//! 参照: `_doc/設計/エクスプローラーの実ファイルの木の実装の設計.md`「判断3」「判断6」。

#[path = "プロジェクトの雛形def/gitattributesの内容を作る.rs"]
mod gitattributesの内容を作る;
#[path = "プロジェクトの雛形def/gitignoreの内容を作る.rs"]
mod gitignoreの内容を作る;
#[path = "プロジェクトの雛形def/新しいプロジェクトのwrite_error.rs"]
mod 新しいプロジェクトのwrite_error;
#[path = "プロジェクトの雛形def/見た目の配布データのread_error.rs"]
mod 見た目の配布データのread_error;
#[path = "プロジェクトの雛形def/雛形のwrite_error.rs"]
mod 雛形のwrite_error;
#[path = "プロジェクトの雛形def/雛形のパスの宣言.rs"]
mod 雛形のパスの宣言;

#[path = "プロジェクトの雛形def/見た目を写す.rs"]
mod 見た目を写す;

use crate::プロジェクトの目印def::プロジェクトの目印;
use crate::実行ファイルのフォルダーのパスの宣言::実行ファイルのフォルダーのパス;
use blitz_design::M不変Data;
use blitz_editor_core::{ルートの生成Error, 絶対ディレクトリパス, 絶対ファイルパス};
pub(crate) use 新しいプロジェクトのwrite_error::新しいプロジェクトのwriteError;
pub(crate) use 見た目の配布データのread_error::見た目の配布データのreadError;
pub(crate) use 雛形のwrite_error::雛形のwriteError;
use 雛形のパスの宣言::雛形のパス;

/// @explain @purpose @contract 新しいプロジェクトの雛形とは、プロジェクトフォルダーの直下へ書く素材のフォルダーと `.gitattributes` と `.gitignore` と目印の組のことである。素材のフォルダーと2つのファイルは、無いものだけ書き、すでにあるものは中身を読まず、書き換えない。利用者のフォルダーにすでにある Git の設定を壊さないためである。
/// 目印は「プロジェクトである」印なので、雛形を書き終えた後の最後に書く。途中で失敗しても目印が無いので、同じフォルダーでもう一度作ると、無いものだけが続きから揃う。
/// 建物と動物の見た目は、実行ファイルの隣の配布データからコピーする。実行ファイルのフォルダーを求められなかった理由も値として持ち、写すときに初めて失敗にする。ランチャーを開くときに求めた1回の結果を使い回すためである。
#[derive(Debug, Clone)]
pub(crate) struct 新しいプロジェクトの雛形 {
    パス: 雛形のパス,
    目印: プロジェクトの目印,
    実行ファイルのフォルダー: Result<実行ファイルのフォルダーのパス, ルートの生成Error>,
}

impl M不変Data for 新しいプロジェクトの雛形 {}

impl 新しいプロジェクトの雛形 {
    /// @explain プロジェクトフォルダーの直下に書く雛形と目印を指し、見た目を写す元の実行ファイルのフォルダーを受け取る。ファイルの有無は確認しない。
    pub(crate) fn fromプロジェクトフォルダーと実行ファイルのフォルダー(
        フォルダー: &絶対ディレクトリパス, 実行ファイルのフォルダー: Result<実行ファイルのフォルダーのパス, ルートの生成Error>
    ) -> Self {
        Self {
            パス: 雛形のパス::ルートから組み立てる(フォルダー.clone()),
            目印: プロジェクトの目印::fromプロジェクトフォルダー(フォルダー),
            実行ファイルのフォルダー,
        }
    }

    /// @explain @contract 素材のフォルダー・`.gitattributes`・`.gitignore`・建物と動物の見た目 の順に、無いものだけを書き、最後に目印を新しく書く。途中で失敗したら、そこで止めて理由を返し、目印は書かない。
    pub(crate) fn try_write雛形と目印(&self) -> Result<(), 新しいプロジェクトのwriteError> {
        self.try_無いものだけ書く()?;
        self.目印.try_write新しい目印()?;
        Ok(())
    }

    fn try_無いものだけ書く(&self) -> Result<(), 雛形のwriteError> {
        self.パス.素材().このディレクトリ().try_ディレクトリを作る().map_err(雛形のwriteError::素材フォルダーを作れない)?;
        Self::try_無ければ書く(self.パス.gitattributes(), gitattributesの内容を作る::calc内容().as_bytes()).map_err(雛形のwriteError::Gitattributesを書けない)?;
        Self::try_無ければ書く(self.パス.gitignore(), gitignoreの内容を作る::calc内容().as_bytes()).map_err(雛形のwriteError::Gitignoreを書けない)?;
        見た目を写す::try_一式を写す(self.パス.このディレクトリ(), &self.実行ファイルのフォルダー)
    }

    // @contract 事前の有無の確認と作成の間にファイルができても上書きしない。
    fn try_無ければ書く(ファイル: &絶対ファイルパス, 内容: &[u8]) -> std::io::Result<()> {
        use std::io::{ErrorKind, Write};
        let mut 書き手 = match blitz_editor_core::ファイルの開き方::無いときだけ作る形.try_開く(ファイル) {
            Ok(書き手) => 書き手,
            Err(理由) if 理由.kind() == ErrorKind::AlreadyExists && ファイル.在るか() => return Ok(()),
            Err(理由) => return Err(理由),
        };
        if let Err(理由) = 書き手.write_all(内容).and_then(|()| 書き手.sync_all()) {
            // @purpose 今作った途中のファイルを再試行で既存のものと取り違えない。
            drop(書き手);
            ファイル.try_消す()?;
            return Err(理由);
        }
        Ok(())
    }
}
