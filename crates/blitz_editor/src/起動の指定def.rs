//! 起動の指定: 人が編集する起動の、プロジェクトフォルダーの指定と、起動の引数からの読み取り。
//!
//! 引数の語を英字にするのは、外部との約束だからである。人が編集する起動は、`--project` で指定したフォルダーで始める。引数なしの起動はブリッツランチャーであり、`エディターの起動の仕方` が振り分けるため、この型が読む引数は1語以上である。
//! エディターを機械で確かめる起動(画面の自動テスト・GPU 時間の計測)の語は、開発用の実行ファイルが読む。本体は、それらの語を知らない。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md` 段階Dの手順(9)の契約の6。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{ルートの生成Error, 絶対ディレクトリパス};

#[path = "起動の指定def/起動の指定のreaderrordef.rs"]
mod 起動の指定のreaderrordef;
pub(crate) use 起動の指定のreaderrordef::起動の指定のreadError;

use crate::ウインドウのある起動def::ウインドウのある起動;

/// 編集する起動のプロジェクトフォルダーを指定する引数の語。
pub(crate) const プロジェクトを指定する語: &str = "--project";

/// 起動の指定とは、人が編集する起動が使い始めるプロジェクトフォルダーのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 起動の指定 {
    プロジェクトフォルダー: 絶対ディレクトリパス,
}

impl M不変Data for 起動の指定 {}
impl MValueObject for 起動の指定 {}

impl 起動の指定 {
    /// 実行ファイルの名前を除いた起動の引数を、最初の語と残りに分けて読む。最初の語は `--project` だけであり、続けてプロジェクトフォルダーを1つ読む。余りは拒む。
    pub(crate) fn try_from最初の語と残りの引数(語: String, 残り: impl IntoIterator<Item = String>) -> Result<Self, 起動の指定のreadError> {
        if 語 != プロジェクトを指定する語 {
            return Err(起動の指定のreadError::知らない引数(語));
        }
        let mut 引数 = 残り.into_iter();
        let プロジェクトフォルダー = match 引数.next().map(絶対ディレクトリパス::try_from起動引数) {
            None | Some(Err(ルートの生成Error::空である)) => return Err(起動の指定のreadError::引数のプロジェクトフォルダーが無い),
            Some(Err(理由)) => return Err(起動の指定のreadError::プロジェクトフォルダーを作れない(理由)),
            Some(Ok(フォルダー)) => フォルダー,
        };
        match 引数.next() {
            Some(余り) => Err(起動の指定のreadError::知らない引数(余り)),
            None => Ok(Self { プロジェクトフォルダー }),
        }
    }

    /// 読んだ起動の指定を、ウインドウのある起動の区別へ移す。
    pub(crate) fn intoウインドウのある起動(self) -> ウインドウのある起動 {
        ウインドウのある起動::編集する(self.プロジェクトフォルダー)
    }
}
