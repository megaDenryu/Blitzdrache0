//! @explain @purpose @see メインでないウインドウの描画面を作る工程。受け取るのはウインドウのハンドルの元、返すのは、装置が選んだキューが提示できると確かめた描画面である。
//! 装置の生成のときに選んだGPUは、メインのウインドウの描画面へ提示できることだけを確認してある。メインでないウインドウが別の画面やアダプタにあると、同じキューから提示できないことがあるため、作るたびに確認する。
//! 参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「操作」の「ウインドウの描画先を作る・消す」

use std::sync::Arc;

use super::GPUの装置;
use crate::error::{ウインドウの描画先Error, レンダラーError};
use crate::renderer::ウインドウのハンドルの元;
use crate::vulkan::surface::ウインドウに結び付く描画面;

impl GPUの装置 {
    /// @explain ハンドルの元から描画面を作り、装置のキューがその描画面へ提示できるかを確認する。提示できないか確認できないときは、作った描画面を破棄してから失敗を返す。
    pub(crate) fn try_メインでないウインドウの描画面を作る(&self, ハンドルの元: Arc<dyn ウインドウのハンドルの元>) -> Result<ウインドウに結び付く描画面, レンダラーError> {
        let 表示ハンドル = ハンドルの元.display_handle()?.as_raw();
        let 描画面 = ウインドウに結び付く描画面::try_new(&self.entry, &self.instance, 表示ハンドル, ハンドルの元)?;
        // @safety 安全性: 物理デバイスとキューファミリ添字はこの装置が選んだものであり、サーフェスは直前に同じinstanceから作った。
        let 提示できるか = unsafe { 描画面.読み込み係().get_physical_device_surface_support(self.physical_device, self.キューファミリ添字, 描画面.サーフェス()) };
        match 提示できるか {
            Ok(true) => Ok(描画面),
            Ok(false) => {
                描画面.破棄する();
                Err(ウインドウの描画先Error::描画面へ提示できない.into())
            }
            Err(エラー) => {
                描画面.破棄する();
                Err(エラー.into())
            }
        }
    }
}
