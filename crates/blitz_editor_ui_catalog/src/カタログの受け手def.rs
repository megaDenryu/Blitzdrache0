//! カタログの受け手: イベントループが呼ぶ受け手。ウインドウを1つ開き、描くたびに状態を進めて画面を借り、画面が求めた操作を状態とウインドウへ当てる。
//! ウインドウの出来事の受け取りは、外部トレイト(winit の `ApplicationHandler`)の実装であり、別のファイルへ分ける。
#[path = "カタログの受け手def/出来事の受け取り.rs"]
mod 出来事の受け取り;

use winit::event_loop::ActiveEventLoop;

use crate::カタログerrordef::カタログError;
use crate::カタログのウインドウdef::カタログのウインドウ;
use crate::カタログの状態def::カタログの状態;

pub(crate) struct カタログの受け手 {
    状態: カタログの状態,
    ウインドウ: Option<カタログのウインドウ>,
    失敗: Option<カタログError>,
}

impl カタログの受け手 {
    pub(crate) fn new() -> Self {
        Self {
            状態: カタログの状態::new(),
            ウインドウ: None,
            失敗: None,
        }
    }

    pub(crate) fn try_into結果(self) -> Result<(), カタログError> {
        self.失敗.map_or(Ok(()), Err)
    }

    fn 失敗して終える(&mut self, イベントループ: &ActiveEventLoop, 理由: カタログError) {
        self.失敗 = Some(理由);
        self.ウインドウ = None;
        イベントループ.exit();
    }
}
