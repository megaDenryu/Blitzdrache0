//! @explain @contract お知らせ欄へ知らせたファイルの操作Result: ファイルを置き換えて作るか開く工程が、ファイルの操作を行って結果を画面のお知らせ欄へ出した後に返す値。
//! 操作の結果とお知らせ欄が変わったかは、いつも一緒に後始末Listへ変えるため、1つの値にする(`部品が求める後始末List::fromお知らせ欄へ知らせたファイルの操作result`)。
//! 保存が外の書き換えのために断られたときの問いは、この値が運ばない。断りは借りた開いているファイルの管理が持ち、エディターが問いにする。

use blitz_editor_view::{エディターの画面, ファイルの操作Result};
use std::time::Instant;

use blitz_chunk_editing_core::シーンのファイルのreadError;
use blitz_chunk_editing_view::チャンク編集のパネル;
use blitz_editor_core::開いている編集ファイルの識別子;

/// @explain @purpose お知らせ欄へ知らせたファイルの操作Resultとは、ファイルの操作Resultと、その操作を行う途中と結果をお知らせ欄へ出したらお知らせ欄が変わったかの組のことである。層4のファイルの操作Result(`ファイルの操作Result`)が複製できないため `M不変Data` を名乗れず、struct であるため `MResult`(列挙だけが名乗る)も名乗れない。そのため設計解釈マーカーを付けない。
#[derive(Debug)]
pub(in crate::エディターdef) struct お知らせ欄へ知らせたファイルの操作Result {
    結果: ファイルの操作Result<シーンのファイルのreadError>,
    お知らせ欄が変わったか: bool,
    作ったか開いたファイル: Option<開いている編集ファイルの識別子>, // 置き換えて作ったか開いたとき、足した新しいファイル。編集中のタブにする
}

impl お知らせ欄へ知らせたファイルの操作Result {
    /// @explain 操作の結果を画面のお知らせ欄へ出し、結果と、お知らせ欄が変わったかの組を作る。操作の途中でお知らせ欄へ出していたなら、先に知らせたかを真で渡す。
    pub(in crate::エディターdef) fn from結果をお知らせ欄へ出して(
        結果: ファイルの操作Result<シーンのファイルのreadError>,
        先に知らせたか: bool,
        作ったか開いたファイル: Option<開いている編集ファイルの識別子>,
        画面: &mut エディターの画面<チャンク編集のパネル>,
        今: Instant,
    ) -> Self {
        let 結果を知らせたか = 画面.お知らせ欄の持ち主mut().applyファイルの操作result(&結果, 今);
        Self {
            結果,
            お知らせ欄が変わったか: 先に知らせたか || 結果を知らせたか,
            作ったか開いたファイル,
        }
    }

    pub(in crate::エディターdef) fn 結果(&self) -> &ファイルの操作Result<シーンのファイルのreadError> {
        &self.結果
    }

    pub(in crate::エディターdef) fn into結果(self) -> ファイルの操作Result<シーンのファイルのreadError> {
        self.結果
    }

    /// @explain 置き換えて作ったか開いたファイル。置き換えなかったときは無い。
    pub(in crate::エディターdef) fn 作ったか開いたファイル(&self) -> Option<開いている編集ファイルの識別子> {
        self.作ったか開いたファイル
    }

    pub(in crate::エディターdef) fn お知らせ欄が変わったか(&self) -> bool {
        self.お知らせ欄が変わったか
    }
}
