//! 重複を持たない登録行と、その追加・解除・時刻の更新。

use blitz_editor_core::{try_同じプロジェクトフォルダーか, 絶対ディレクトリパス};
use super::{一覧の操作Error, 最後に開いた時刻, 登録したプロジェクト};

/// 登録したプロジェクトの行とは、同じフォルダーを2行にしない一覧の内容のことである。
#[derive(Default)]
pub(super) struct 登録したプロジェクトの行(Vec<登録したプロジェクト>);

impl 登録したプロジェクトの行 {
    pub(super) fn try_追加する(&mut self, 行: 登録したプロジェクト) -> std::io::Result<()> {
        if self.try_行の位置(行.フォルダー())?.is_none() {
            self.0.push(行);
        }
        Ok(())
    }

    pub(super) fn try_外す(&mut self, フォルダー: &絶対ディレクトリパス) -> std::io::Result<()> {
        if let Some(位置) = self.try_行の位置(フォルダー)? {
            self.0.remove(位置);
        }
        Ok(())
    }

    pub(super) fn try_今開いた(&mut self, フォルダー: &絶対ディレクトリパス) -> Result<(), 一覧の操作Error> {
        let 今 = 最後に開いた時刻::try_今()?;
        if let Some(位置) = self.try_行の位置(フォルダー)? {
            self.0[位置] = 登録したプロジェクト::new(self.0[位置].フォルダー().clone(), 今);
        }
        Ok(())
    }

    pub(super) fn 新しい順の行(&self) -> Vec<&登録したプロジェクト> {
        let mut 行: Vec<_> = self.0.iter().collect();
        行.sort_by_key(|行| std::cmp::Reverse(行.最後に開いた時刻()));
        行
    }

    fn try_行の位置(&self, フォルダー: &絶対ディレクトリパス) -> std::io::Result<Option<usize>> {
        for (位置, 行) in self.0.iter().enumerate() {
            if try_同じプロジェクトフォルダーか(行.フォルダー(), フォルダー)? {
                return Ok(Some(位置));
            }
        }
        Ok(None)
    }
}
