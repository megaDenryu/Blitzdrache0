// @explain フォルダーの選択と、目印の有無に応じた承認から、登録するフォルダーを返す工程。
use super::ランチャーの操作error::ランチャーの操作Error;
use crate::プロジェクトの目印def::{プロジェクトの目印, 目印のreadError};
use crate::プロジェクトの雛形def::新しいプロジェクトの雛形;
use crate::実行ファイルのフォルダーのパスの宣言::実行ファイルのフォルダーのパス;
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{ルートの生成Error, 絶対ディレクトリパス};
use blitz_editor_view::ファイルの選び方;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ランチャーへの登録Kind {
    新しく作る,
    既存のプロジェクトを追加する,
}
impl M不変Data for ランチャーへの登録Kind {}
impl MValueObject for ランチャーへの登録Kind {}

// @explain 実行ファイルのフォルダーは、新しく作るときに見た目の配布データを読む場所である。
pub(super) fn try_登録するフォルダーを選ぶ(
    選び方: &ファイルの選び方,
    種類: ランチャーへの登録Kind,
    実行ファイルのフォルダー: &Result<実行ファイルのフォルダーのパス, ルートの生成Error>,
) -> Result<Option<絶対ディレクトリパス>, ランチャーの操作Error> {
    let Some(フォルダー) = 選び方.プロジェクトフォルダーを選ぶ() else { return Ok(None) };
    let 目印 = プロジェクトの目印::fromプロジェクトフォルダー(&フォルダー);
    match 目印.try_read() {
        Ok(_) => {}
        Err(目印のreadError::目印が無い) => {
            let 作るか = match 種類 {
                ランチャーへの登録Kind::新しく作る => true,
                ランチャーへの登録Kind::既存のプロジェクトを追加する => 選び方.新しいプロジェクトにするか聞く(&フォルダー),
            };
            if !作るか {
                return Ok(None);
            }
            新しいプロジェクトの雛形::fromプロジェクトフォルダーと実行ファイルのフォルダー(&フォルダー, 実行ファイルのフォルダー.clone()).try_write雛形と目印()?;
            // @contract 作成と競合した既存の目印も、読める場合だけ登録する。
            目印.try_read().map_err(|理由| ランチャーの操作Error::目印を読めない {
                フォルダー: フォルダー.clone(), 理由
            })?;
        }
        Err(理由) => return Err(ランチャーの操作Error::目印を読めない { フォルダー, 理由 }),
    }
    Ok(Some(フォルダー))
}
