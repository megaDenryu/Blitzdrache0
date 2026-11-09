#[path = "ランチャーの受け手def/出来事の受け取り.rs"]
mod 出来事の受け取り;

use super::ランチャーerrordef::ランチャーError;
use super::ランチャーのウインドウdef::ランチャーのウインドウ;
use super::ランチャーのプロジェクト管理def::ランチャーのプロジェクト管理;
use blitz_editor_core::エディターの利用者ごとの設定のパス;
use blitz_editor_view::ファイルの選び方;

pub(super) struct ランチャーの受け手 {
    プロジェクト: ランチャーのプロジェクト管理,
    ウインドウ: Option<ランチャーのウインドウ>,
    失敗: Option<ランチャーError>,
}
impl ランチャーの受け手 {
    pub(super) fn try_new(選び方: ファイルの選び方) -> Result<Self, ランチャーError> {
        let 保存先 = エディターの利用者ごとの設定のパス::try_osの利用者の設定フォルダーから組み立てる()?;
        Ok(Self {
            プロジェクト: ランチャーのプロジェクト管理::read(保存先, 選び方),
            ウインドウ: None,
            失敗: None,
        })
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
