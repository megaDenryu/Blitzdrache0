use super::ランチャーの操作error::ランチャーの操作Error;
use super::ランチャーの登録行def::ランチャーの登録行;
use crate::ブリッツランチャーのプロジェクトの一覧def::ブリッツランチャーのプロジェクトの一覧;
use blitz_design::M不変Data;
use blitz_editor_core::絶対ディレクトリパス;
use blitz_editor_view::ブリッツランチャーの画面def::{ランチャーの行の番号, ランチャーの表示行};

/// @explain ランチャーの登録行Listとは、一覧から作った登録行を、最後に開いた時刻の新しい順に並べたもののことである。
#[derive(Clone)]
pub(super) struct ランチャーの登録行List(Vec<ランチャーの登録行>);
impl M不変Data for ランチャーの登録行List {}
impl ランチャーの登録行List {
    /// @explain 一覧の各行のフォルダーと目印を確認して作る。ファイルは読まない。
    pub(super) fn from一覧(一覧: &ブリッツランチャーのプロジェクトの一覧) -> Self {
        let 行list = 一覧.新しい順の行().into_iter().enumerate().map(|(番号, 行)| ランチャーの登録行::from一覧の行(ランチャーの行の番号::from表示順(番号), 行)).collect();
        Self(行list)
    }
    pub(super) fn 表示行list(&self) -> Vec<&ランチャーの表示行> {
        self.0.iter().map(ランチャーの登録行::表示行).collect()
    }
    pub(super) fn try_対象のフォルダー(&self, 番号: ランチャーの行の番号) -> Result<&絶対ディレクトリパス, ランチャーの操作Error> {
        self.try_登録行(番号).map(ランチャーの登録行::フォルダー)
    }
    pub(super) fn try_開ける対象のフォルダー(&self, 番号: ランチャーの行の番号) -> Result<&絶対ディレクトリパス, ランチャーの操作Error> {
        let 行 = self.try_登録行(番号)?;
        if 行.表示行().状態().開く操作ができるか() {
            Ok(行.フォルダー())
        } else {
            Err(ランチャーの操作Error::開けない行)
        }
    }
    fn try_登録行(&self, 番号: ランチャーの行の番号) -> Result<&ランチャーの登録行, ランチャーの操作Error> {
        self.0.get(番号.添字()).ok_or(ランチャーの操作Error::行が無い)
    }
}
