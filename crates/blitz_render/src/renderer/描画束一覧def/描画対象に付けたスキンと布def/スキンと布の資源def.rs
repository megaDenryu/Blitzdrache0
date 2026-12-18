//! @explain @purpose スキンと布のGPU資源の組。どちらも0か1つである。描画束の追加が作ってまだ付けていないもの、レンダラーが付けているもの、
//! 描画束の解除が外して破棄待ちへ預けたものの3つを、同じ1つの型で表す。3つとも中身と破棄の仕方が同じであり、
//! 違うのはGPUがいつ使い終えるかだけだからである。
//!
//! 破棄と合わせる操作が値を消費するのは、作った資源を付け忘れも破棄し忘れもしない形を型で表すためである。

use super::付けたスキンdef::付けたスキン;
use super::付けた布def::付けた布;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::描画束id::描画束ID;

/// @explain スキンと布のGPU資源の組。既定の値は、スキンも布も持たない組である。
#[must_use = "スキンと布の資源は、付けるか破棄待ちへ預けるか破棄しなければGPU資源が漏れる"]
#[derive(Default)]
pub(in crate::renderer) struct スキンと布の資源 {
    スキン: Option<付けたスキン>,
    布: Option<付けた布>,
}

impl スキンと布の資源 {
    pub(in crate::renderer) fn new(スキン: Option<付けたスキン>, 布: Option<付けた布>) -> Self {
        Self { スキン, 布 }
    }

    pub(in crate::renderer) fn スキン(&self) -> Option<&付けたスキン> {
        self.スキン.as_ref()
    }

    pub(in crate::renderer) fn 布(&self) -> Option<&付けた布> {
        self.布.as_ref()
    }

    // @explain @contract 足すものが持つスキンと布をこちらへ移す。注意: 同じ種類を両方が持つのは呼び出し元のバグである。上書きすると前のGPU資源を辿れなくなり漏れる。
    pub(in crate::renderer) fn 合わせる(&mut self, 足すもの: Self) {
        let Self { スキン, 布 } = 足すもの;
        if let Some(スキン) = スキン {
            assert!(self.スキン.is_none(), "スキンを付けている状態へ2つ目のスキンを付けた(作る前にスキンは1つまでを確認する不変条件に違反した)");
            self.スキン = Some(スキン);
        }
        if let Some(布) = 布 {
            assert!(self.布.is_none(), "布を付けている状態へ2つ目の布を付けた(作る前に布は1つまでを確認する不変条件に違反した)");
            self.布 = Some(布);
        }
    }

    // @explain その描画束の描画対象へ付けたスキンと布を取り出す。残るのは別の描画束へ付けたものだけである。
    pub(in crate::renderer) fn take描画束の分(&mut self, 描画束の番号: 描画束ID) -> Self {
        Self {
            スキン: self.スキン.take_if(|スキン| スキン.対象().描画束の番号() == 描画束の番号),
            布: self.布.take_if(|布| 布.対象().描画束の番号() == 描画束の番号),
        }
    }

    // @explain @contract 登録の無い描画束を解除するときに、その番号から外したものが空であることを確認して手放す。
    // 注意: 付けたスキンと布は登録のある描画束にしか無い(解除で一緒に外れる)。空でないなら、その不変条件が破れている。
    pub(in crate::renderer) fn 空であることを確かめる(self) {
        assert!(self.スキン.is_none() && self.布.is_none(), "登録の無い描画束へ付けたスキンか布が残っていた(描画束の解除でスキンと布を一緒に外す不変条件に違反した)");
    }

    // @contract 前提: GPUがこの資源を使い終えている(まだ1度も描いていないか、破棄待ちを経たか、GPUの全作業の完了を待った)。
    pub(in crate::renderer) fn 破棄する(self, device: &GPUデバイス) {
        if let Some(スキン) = self.スキン {
            スキン.破棄する(device);
        }
        if let Some(布) = self.布 {
            布.破棄する(device);
        }
    }
}
