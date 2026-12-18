#[path = "ランチャーの受け手def/出来事の受け取り.rs"]
mod 出来事の受け取り;

use super::ランチャーerror::ランチャーError;
use super::ランチャーのイベントループの届け先def::ランチャーのイベントループの届け先;
use super::ランチャーのウインドウdef::ランチャーのウインドウ;
use super::ランチャーのプロジェクト管理def::ランチャーのプロジェクト管理;
use crate::実行ファイルのフォルダーのパスの宣言::実行ファイルのフォルダーのパス;
use blitz_editor_core::{エディターの利用者ごとの設定のパス, ルートの生成Error};
use blitz_editor_view::ファイルの選び方;
use std::sync::Arc;

pub(super) struct ランチャーの受け手 {
    プロジェクト: ランチャーのプロジェクト管理,
    ウインドウ: Option<ランチャーのウインドウ>,
    失敗: Option<ランチャーError>,
}
impl ランチャーの受け手 {
    /// @explain 実行ファイルのフォルダーは、新しく作るプロジェクトへコピーする見た目の配布データの場所を答える。
    pub(super) fn from保存先と選び方と届け先(
        保存先: エディターの利用者ごとの設定のパス,
        選び方: ファイルの選び方,
        届け先: Arc<ランチャーのイベントループの届け先>,
        実行ファイルのフォルダー: Result<実行ファイルのフォルダーのパス, ルートの生成Error>,
    ) -> Self {
        Self {
            プロジェクト: ランチャーのプロジェクト管理::read(保存先, 選び方, 届け先, 実行ファイルのフォルダー),
            ウインドウ: None,
            失敗: None,
        }
    }
    pub(super) fn try_into結果(self) -> Result<(), ランチャーError> {
        self.失敗.map_or(Ok(()), Err)
    }
    fn 失敗して終える(&mut self, イベントループ: &winit::event_loop::ActiveEventLoop, 理由: ランチャーError) {
        self.失敗 = Some(理由);
        self.ウインドウ = None;
        イベントループ.exit();
    }
}
