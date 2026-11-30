//! カタログの受け手: イベントループが呼ぶ受け手。ウインドウを1つ開き、描くたびに状態を進めて画面を作り、画面が求めた操作を状態へ当てる。
//! ウインドウの出来事の受け取りは、外部トレイト(winit の `ApplicationHandler`)の実装であり、別のファイルへ分ける。
//! ウインドウと失敗の理由は、受け手の段階(未起動・動作中・失敗・閉じた)として1つの値で持つ。
#[path = "カタログの受け手def/受け手の段階def.rs"]
mod 受け手の段階def;
#[path = "カタログの受け手def/出来事の受け取り.rs"]
mod 出来事の受け取り;

use std::time::Instant;

use winit::event_loop::ActiveEventLoop;

use self::受け手の段階def::受け手の段階;
use crate::カタログerrordef::カタログError;
use crate::カタログの操作def::カタログの操作;
use crate::カタログの状態def::カタログの状態;

pub(crate) struct カタログの受け手 {
    状態: カタログの状態,
    段階: 受け手の段階,
}

impl カタログの受け手 {
    pub(crate) fn new() -> Self {
        Self {
            状態: カタログの状態::new(),
            段階: 受け手の段階::未起動,
        }
    }

    pub(crate) fn try_into結果(self) -> Result<(), カタログError> {
        self.段階.try_into結果()
    }

    // 描画1回ぶん状態を進めて画面を作り、ウインドウへ描かせ、画面が求めた操作を当てる。
    fn 描いて操作を当てる(&mut self, イベントループ: &ActiveEventLoop, 今: Instant) {
        let Some(ウインドウ) = self.段階.動作中のウインドウmut() else { return };
        let 画面 = self.状態.update描画1回ぶん(今);
        match ウインドウ.try_render画面(画面, 今) {
            Ok(操作list) => self.apply操作list(操作list),
            Err(理由) => self.失敗して終える(イベントループ, 理由),
        }
    }

    // 画面が求めた操作を、状態へ当てる。操作があれば、次の描画を求める。テーマは、ウインドウが描くときに、画面が見せるデザインへ合わせる。
    fn apply操作list(&mut self, 操作list: Vec<カタログの操作>) {
        if 操作list.is_empty() {
            return;
        }
        for 操作 in 操作list {
            self.状態.apply操作(操作);
        }
        if let Some(ウインドウ) = self.段階.動作中のウインドウmut() {
            ウインドウ.再描画を求める();
        }
    }

    fn 失敗して終える(&mut self, イベントループ: &ActiveEventLoop, 理由: カタログError) {
        self.段階 = 受け手の段階::失敗(Box::new(理由));
        イベントループ.exit();
    }
}
