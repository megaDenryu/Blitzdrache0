//! @explain @purpose UIメッシュ用バッファの破棄待ち: 使われなくなった使い回すUIメッシュを配置していたバッファと、コピーし終えた転送元のバッファを、進行中のフレームが読み終えるまで預かる一覧。
//! UIテクスチャの破棄待ち(`UIテクスチャの破棄待ち`)と同じ規律であり、預けてから進行中フレーム数ぶんの提示したフレームを経たものだけを捨てる。
//!
//! 注意: `Drop`を持たない。破棄する時期はレンダラーのフレームが提示まで進んだかで決め、残りがある場合は配置係の`破棄する`で捨てる。

use crate::vulkan::allocator::専用メモリ付きバッファ;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::sync::進行中フレーム数;

// @explain 外したバッファ1本と、捨てるまでに待つ残りの提示したフレームの数の組。
struct 破棄を待つバッファ {
    バッファ: 専用メモリ付きバッファ,
    残りフレーム: usize,
}

impl 破棄を待つバッファ {
    // @explain 残りを1減らし、0になったらGPUから捨てて真を返す。
    fn 残りを1減らして待ち終えたら捨てる(&mut self, device: &GPUデバイス) -> bool {
        self.残りフレーム = self.残りフレーム.saturating_sub(1);
        let 待ち終えたか = self.残りフレーム == 0;
        if 待ち終えたか {
            self.バッファ.破棄する(device);
        }
        待ち終えたか
    }
}

pub(super) struct UIメッシュ用バッファの破棄待ち {
    破棄を待つバッファlist: Vec<破棄を待つバッファ>,
}

impl UIメッシュ用バッファの破棄待ち {
    pub(super) fn empty() -> Self {
        Self { 破棄を待つバッファlist: Vec::new() }
    }

    /// @explain @contract 使われなくなったバッファを預ける。この時点で、このバッファを読む描画は進行中フレーム数ぶんまで発行済みでありうる。
    pub(super) fn 預ける(&mut self, バッファ: 専用メモリ付きバッファ) {
        self.破棄を待つバッファlist.push(破棄を待つバッファ {
            バッファ, 残りフレーム: 進行中フレーム数
        });
    }

    /// @contract @explain 前提: 提示したフレーム1つにつきちょうど1回呼ぶ。残りを1減らし、0になったものを捨てる。
    pub(super) fn update(&mut self, device: &GPUデバイス) {
        self.破棄を待つバッファlist.retain_mut(|待ち| !待ち.残りを1減らして待ち終えたら捨てる(device));
    }

    /// @contract 前提: 呼び出し元がGPUの全作業の完了を待っている。
    pub(super) fn 全て破棄する(&mut self, device: &GPUデバイス) {
        for 待ち in self.破棄を待つバッファlist.drain(..) {
            待ち.バッファ.破棄する(device);
        }
    }
}
