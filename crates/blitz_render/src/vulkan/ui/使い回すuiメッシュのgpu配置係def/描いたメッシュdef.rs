//! @explain @purpose 描いたメッシュ: 配置係が覚える、描いた使い回すUIメッシュ1つの、配置済みのバッファと、最後の提示の後に描いたかの組。
//! GPUメモリに配置する条件(続けて2回の描画で来た)と捨てる条件(提示したフレームで1度も描かなかった)の判断は、この2つの状態だけを読むため、この型が持つ。

use ash::vk;

use super::uiメッシュ用バッファの破棄待ちdef::UIメッシュ用バッファの破棄待ち;
use super::使い回すUIメッシュの描画用バッファ;
use crate::error::レンダラーError;
use crate::vulkan::allocator::{GPU資源の確保係, 専用メモリ付きバッファ};
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::ui::geometry::bytes;
use crate::使い回すuiメッシュdef::使い回すUIメッシュ;

pub(super) struct 描いたメッシュ {
    配置済みのバッファ: Option<専用メモリ付きバッファ>, // 頂点を先頭から、インデックスをその直後から配置したデバイスローカルのバッファ。まだ配置していなければ無い
    この描画で描いたか: bool,                           // 最後の提示の後に描いたか。提示の後の`update描画終了時`で偽へ戻す
}

impl 描いたメッシュ {
    /// @explain 初めて描いたメッシュ。まだ配置しない。
    pub(super) fn new() -> Self {
        Self {
            配置済みのバッファ: None,
            この描画で描いたか: true,
        }
    }

    /// @explain @contract どのバッファから描くかを答え、この描画で描いたことを覚える。前の描画で描いてまだ配置していなければ、ここで送り先を確保し、配置済みとする。
    /// 前提: 新規に配置するバッファを返したら、呼び出し元は同じフレームの中でそのメッシュの転送を作って積む。転送を積む前にエラーを返したときは、レンダラーを捨てる(`try_一フレーム描画する`の`Err`の約束)。
    /// 捨てずに続けると、中身の無いバッファを配置済みとして描くことになる。
    pub(super) fn try_描画用バッファを用意する(&mut self, 確保係: &GPU資源の確保係<'_>, メッシュ: &使い回すUIメッシュ) -> Result<使い回すUIメッシュの描画用バッファ, レンダラーError> {
        // @explain 偽なら、前の描画で描いて提示の後まで残り、この描画ではまだ描いていない。真なら、この描画で別のウインドウが先に描いた。
        let 前の描画から続けて描くか = !self.この描画で描いたか;
        self.この描画で描いたか = true;
        if let Some(バッファ) = &self.配置済みのバッファ {
            return Ok(使い回すUIメッシュの描画用バッファ::配置済みのバッファ(バッファ.バッファのハンドル()));
        }
        if !前の描画から続けて描くか {
            return Ok(使い回すUIメッシュの描画用バッファ::このフレームのバッファ);
        }
        let 用途 = vk::BufferUsageFlags::VERTEX_BUFFER | vk::BufferUsageFlags::INDEX_BUFFER | vk::BufferUsageFlags::TRANSFER_DST;
        let バッファ = 確保係.try_デバイスローカルバッファを確保する(bytes::to_vulkanのバイト単位値(bytes::calc頂点とインデックスのバイト数(メッシュ)), 用途)?;
        let ハンドル = バッファ.バッファのハンドル();
        self.配置済みのバッファ = Some(バッファ);
        Ok(使い回すUIメッシュの描画用バッファ::新規に配置するバッファ(ハンドル))
    }

    /// @explain @contract 提示したフレームの後に呼ぶ。この描画で描いたなら、次の描画へ残して真を返す。描かなかったなら、配置済みのバッファを破棄待ちへ預けて偽を返す。
    pub(super) fn update描画終了時(&mut self, 破棄待ち: &mut UIメッシュ用バッファの破棄待ち) -> bool {
        if self.この描画で描いたか {
            self.この描画で描いたか = false;
            return true;
        }
        if let Some(バッファ) = self.配置済みのバッファ.take() {
            破棄待ち.預ける(バッファ);
        }
        false
    }

    /// @contract @explain 前提: 呼び出し元がGPUの全作業の完了を待っている。配置済みのバッファがあれば捨てる。
    pub(super) fn 破棄する(&self, device: &GPUデバイス) {
        if let Some(バッファ) = &self.配置済みのバッファ {
            バッファ.破棄する(device);
        }
    }
}
