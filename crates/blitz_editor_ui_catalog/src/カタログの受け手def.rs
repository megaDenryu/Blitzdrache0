//! カタログの受け手: イベントループが呼ぶ受け手。ウインドウを1つ開き、描くたびに状態を進めて画面を作り、画面が求めた操作を状態とウインドウへ当てる。
//! ウインドウの出来事の受け取りは、外部トレイト(winit の `ApplicationHandler`)の実装であり、別のファイルへ分ける。
#[path = "カタログの受け手def/出来事の受け取り.rs"]
mod 出来事の受け取り;

use std::time::Instant;

use winit::event_loop::ActiveEventLoop;

use crate::カタログerrordef::カタログError;
use crate::カタログのウインドウdef::カタログのウインドウ;
use crate::カタログの操作def::カタログの操作;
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

    // 描画1回ぶん状態を進めて画面を作り、ウインドウへ描かせ、画面が求めた操作を当てる。
    fn 描いて操作を当てる(&mut self, イベントループ: &ActiveEventLoop, 今: Instant) {
        let Some(ウインドウ) = self.ウインドウ.as_mut() else { return };
        let 画面 = self.状態.update描画1回ぶん(今);
        match ウインドウ.try_render画面(画面, 今) {
            Ok(操作list) => self.apply操作list(操作list),
            Err(理由) => self.失敗して終える(イベントループ, 理由),
        }
    }

    // 画面が求めた操作を、状態へ当てる。画面のデザインを選んだ操作は、状態の切り替えとテーマの当て直しを、この1か所で行う。操作があれば、次の描画を求める。
    fn apply操作list(&mut self, 操作list: Vec<カタログの操作>) {
        if 操作list.is_empty() {
            return;
        }
        for 操作 in 操作list {
            self.状態.apply操作(操作);
            if let (カタログの操作::デザインを選んだ(デザイン), Some(ウインドウ)) = (操作, self.ウインドウ.as_ref()) {
                ウインドウ.テーマを当てる(デザイン);
            }
        }
        if let Some(ウインドウ) = self.ウインドウ.as_mut() {
            ウインドウ.再描画を求める();
        }
    }

    fn 失敗して終える(&mut self, イベントループ: &ActiveEventLoop, 理由: カタログError) {
        self.失敗 = Some(理由);
        self.ウインドウ = None;
        イベントループ.exit();
    }
}
