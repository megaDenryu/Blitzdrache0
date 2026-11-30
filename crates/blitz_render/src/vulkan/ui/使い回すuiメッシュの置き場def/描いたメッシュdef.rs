//! 描いたメッシュ: 置き場が覚える、描いた使い回すUIメッシュ1つの、置いたバッファと、最後の提示の後に描いたかの組。
//! 置く条件(続けて2回の描画で来た)と捨てる条件(提示したフレームで1度も描かなかった)の判断は、この2つの状態だけを読むため、この型が持つ。

use ash::vk;

use super::使い回すUIメッシュを描くバッファ;
use super::置いたuiメッシュの破棄待ちdef::置いたUIメッシュの破棄待ち;
use crate::error::レンダラーError;
use crate::vulkan::allocator::{GPU資源の確保係, 専用メモリ付きバッファ};
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::ui::geometry::bytes;
use crate::使い回すuiメッシュdef::使い回すUIメッシュ;

pub(super) struct 描いたメッシュ {
    置いたバッファ: Option<専用メモリ付きバッファ>, // 頂点を先頭から、インデックスをその直後から置いたデバイスローカルのバッファ。まだ置いていなければ無い
    この描画で描いたか: bool,                        // 最後の提示の後に描いたか。提示の後の`update描画の終わり`で偽へ戻す
}

impl 描いたメッシュ {
    /// 初めて描いたメッシュ。まだ置かない。
    pub(super) fn new() -> Self {
        Self {
            置いたバッファ: None,
            この描画で描いたか: true,
        }
    }

    /// どのバッファから描くかを答え、この描画で描いたことを覚える。前の描画で描いてまだ置いていなければ、ここで置く先を確保する。
    pub(super) fn try_描くバッファを用意する(&mut self, 確保係: &GPU資源の確保係<'_>, メッシュ: &使い回すUIメッシュ) -> Result<使い回すUIメッシュを描くバッファ, レンダラーError> {
        // 偽なら、前の描画で描いて提示の後まで残り、この描画ではまだ描いていない。真なら、この描画で別のウインドウが先に描いた。
        let 前の描画から続けて描くか = !self.この描画で描いたか;
        self.この描画で描いたか = true;
        if let Some(バッファ) = &self.置いたバッファ {
            return Ok(使い回すUIメッシュを描くバッファ::置いたバッファ(バッファ.バッファのハンドル()));
        }
        if !前の描画から続けて描くか {
            return Ok(使い回すUIメッシュを描くバッファ::このフレームのバッファ);
        }
        let 用途 = vk::BufferUsageFlags::VERTEX_BUFFER | vk::BufferUsageFlags::INDEX_BUFFER | vk::BufferUsageFlags::TRANSFER_DST;
        let バッファ = 確保係.try_デバイスローカルバッファを確保する(bytes::toバイトの位置(bytes::calc置くバイト数(メッシュ)), 用途)?;
        let ハンドル = バッファ.バッファのハンドル();
        self.置いたバッファ = Some(バッファ);
        Ok(使い回すUIメッシュを描くバッファ::今置いたバッファ(ハンドル))
    }

    /// 提示したフレームの後に呼ぶ。この描画で描いたなら、次の描画へ残して真を返す。描かなかったなら、置いたバッファを破棄待ちへ預けて偽を返す。
    pub(super) fn update描画の終わり(&mut self, 破棄待ち: &mut 置いたUIメッシュの破棄待ち) -> bool {
        if self.この描画で描いたか {
            self.この描画で描いたか = false;
            return true;
        }
        if let Some(バッファ) = self.置いたバッファ.take() {
            破棄待ち.預ける(バッファ);
        }
        false
    }

    /// 前提: 呼び出し元がGPUの全作業の完了を待っている。置いたバッファがあれば捨てる。
    pub(super) fn 破棄する(&self, device: &GPUデバイス) {
        if let Some(バッファ) = &self.置いたバッファ {
            バッファ.破棄する(device);
        }
    }
}
