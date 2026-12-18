//! @explain @purpose ウインドウとVulkanの接続点であるサーフェスと、そのサーフェスを作ったウインドウのハンドルの元を1つに持つ型。
//! サーフェスとハンドルの元は同時に生まれ、サーフェスを破棄した後にだけハンドルの元を手放すという順を持つため、同じ型に置く。
//!
//! 注意: `破棄する`はハンドルの元を手放さない。ハンドルの元は、この型の値が捨てられるときに手放される。この型を持つウインドウの描画先は破棄の後に値ごと捨てられるため、ハンドルの元を手放すのは常にサーフェスの破棄より後になる。

use std::sync::Arc;

use ash::vk;

use crate::error::レンダラーError;
use crate::renderer::ウインドウのハンドルの元;

pub(crate) struct ウインドウに結び付く描画面 {
    読み込み係: ash::khr::surface::Instance,
    サーフェス: vk::SurfaceKHR,
    _ハンドルの元: Arc<dyn ウインドウのハンドルの元>, // 注意: 値は読まれないが、サーフェスより長く保持し続けることに意味がある
}

impl ウインドウに結び付く描画面 {
    pub(in crate::vulkan) fn try_new(entry: &ash::Entry, instance: &ash::Instance, 表示ハンドル: raw_window_handle::RawDisplayHandle, ハンドルの元: Arc<dyn ウインドウのハンドルの元>) -> Result<Self, レンダラーError> {
        let ウインドウハンドル = ハンドルの元.window_handle()?.as_raw();
        let 読み込み係 = ash::khr::surface::Instance::new(entry, instance);
        // @safety 安全性: raw-window-handleの契約が保証するのは、生のハンドルが取り出した`&self`の借用のあいだ有効であることだけであり、サーフェスの寿命まで有効であることは保証しない。この型はwgpuと同じ考え方に立ち、ハンドルを返せる値(ハンドルの元)を所有し続けて、その値が生きているあいだネイティブのウインドウも生きていることに寿命を頼る。ハンドルの元は`破棄する`の後まで手放さない(冒頭の注意)。今想定するのはWindowsの`winit::window::Window`(を`Arc`で共有したもの)だけであり、値が生きていてもネイティブのウインドウが先に消える環境(Androidなど)はこの前提の外である。表示ハンドルは、呼び出し元が同じハンドルの元から取り出したものである。entry・instanceは呼び出し元が直前に生成済みで有効。
        let サーフェス = unsafe { ash_window::create_surface(entry, instance, 表示ハンドル, ウインドウハンドル, None)? };
        Ok(Self {
            読み込み係,
            サーフェス,
            _ハンドルの元: ハンドルの元,
        })
    }

    pub(crate) fn 読み込み係(&self) -> &ash::khr::surface::Instance {
        &self.読み込み係
    }

    pub(crate) fn サーフェス(&self) -> vk::SurfaceKHR {
        self.サーフェス
    }

    /// @contract 前提: このサーフェスから作ったスワップチェーンは、呼び出し元がすべて破棄済みである。サーフェスの属するinstanceはまだ破棄していない。
    pub(crate) fn 破棄する(&self) {
        // @safety 安全性: サーフェスはSelfが唯一の所有者で、作ったスワップチェーンの破棄は呼び出し元が済ませている(前提)。
        unsafe { self.読み込み係.destroy_surface(self.サーフェス, None) };
    }
}
