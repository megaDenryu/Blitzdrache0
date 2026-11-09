// フォルダーの選択と、目印の有無に応じた承認から、登録するフォルダーを返す工程。
use super::ランチャーの操作errordef::ランチャーの操作Error;
use crate::プロジェクトの目印def::{プロジェクトの目印, 目印のreadError};
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::絶対ディレクトリパス;
use blitz_editor_view::ファイルの選び方;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ランチャーへの登録Kind {
    新しく作る,
    既存を追加する,
}
impl M不変Data for ランチャーへの登録Kind {}
impl MValueObject for ランチャーへの登録Kind {}

pub(super) fn try_登録するフォルダーを選ぶ(種類: ランチャーへの登録Kind) -> Result<Option<絶対ディレクトリパス>, ランチャーの操作Error> {
    let 選び方 = ファイルの選び方::OS標準の画面で選ぶ;
    let Some(フォルダー) = 選び方.プロジェクトフォルダーを選ぶ() else { return Ok(None) };
    match プロジェクトの目印::try_read(&フォルダー) {
        Ok(_) => {}
        Err(目印のreadError::目印が無い) => {
            let 作るか = match 種類 {
                ランチャーへの登録Kind::新しく作る => true,
                ランチャーへの登録Kind::既存を追加する => 選び方.新しいプロジェクトにするか聞く(&フォルダー),
            };
            if !作るか {
                return Ok(None);
            }
            プロジェクトの目印::try_作る(&フォルダー)?;
            // 作成と競合した既存の目印も、読める場合だけ登録する。
            プロジェクトの目印::try_read(&フォルダー)?;
        }
        Err(理由) => return Err(理由.into()),
    }
    Ok(Some(フォルダー))
}
