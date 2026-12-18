//! @explain 重複を持たない登録行と、その追加・解除・時刻の更新。

use super::{一覧の操作Error, 最後に開いた時刻, 登録したプロジェクト};
use blitz_editor_core::{try_同じプロジェクトフォルダーか, 絶対ディレクトリパス};

/// @explain @contract 登録したプロジェクトListとは、同じフォルダーを2行にしない一覧の内容のことである。
#[derive(Default)]
pub(super) struct 登録したプロジェクトList(Vec<登録したプロジェクト>);

impl 登録したプロジェクトList {
    pub(super) fn 追加する(&mut self, 行: 登録したプロジェクト) {
        if self.行の位置(行.フォルダー()).is_none() {
            self.0.push(行);
        }
    }

    pub(super) fn 外す(&mut self, フォルダー: &絶対ディレクトリパス) {
        if let Some(位置) = self.行の位置(フォルダー) {
            self.0.remove(位置);
        }
    }

    pub(super) fn try_最後に開いた時刻を今にする(&mut self, フォルダー: &絶対ディレクトリパス) -> Result<(), 一覧の操作Error> {
        let 今 = 最後に開いた時刻::try_new()?;
        if let Some(位置) = self.行の位置(フォルダー) {
            self.0[位置] = 登録したプロジェクト::new(self.0[位置].フォルダー().clone(), 今);
        }
        Ok(())
    }

    pub(super) fn 新しい順の行(&self) -> Vec<&登録したプロジェクト> {
        let mut 行list: Vec<_> = self.0.iter().collect();
        行list.sort_by_key(|行| std::cmp::Reverse(行.最後に開いた時刻()));
        行list
    }

    fn 行の位置(&self, フォルダー: &絶対ディレクトリパス) -> Option<usize> {
        self.0.iter().position(|行| 同じフォルダーか(行.フォルダー(), フォルダー))
    }
}

/// @explain @purpose 実体の比較に失敗した組は、絶対パスの表記が同じときだけ同じとする。外したドライブの行などで比較が失敗しても、ほかの行を失わないためである。
fn 同じフォルダーか(一方: &絶対ディレクトリパス, 他方: &絶対ディレクトリパス) -> bool {
    match try_同じプロジェクトフォルダーか(一方, 他方) {
        Ok(同じか) => 同じか,
        Err(理由) => {
            log::warn!("[blitz_editor] プロジェクトフォルダー {一方} と {他方} が同じ実体かを確認できなかった。絶対パスの表記で比べる: {理由}");
            一方 == 他方
        }
    }
}
