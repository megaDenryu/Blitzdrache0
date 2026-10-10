//! ホストへ写した読み戻しバッファを、対象ごとの読み戻し画像へ開く読み出し元。論理デバイスと読み戻しバッファの2つを組で持ち、どの成分の型で開くかだけをメソッドで選ばせる。
//! 開く寸法は、読み戻しバッファが確保のときに記録した転送元の画像の寸法である。提示画像の色形式は持たない。色形式を読むのは提示画像を開くときだけであり、提示画像の読み戻しの種類がその値を持って渡す。
//!
//! 寸法を読み戻しバッファから読むのは、開く工程へ寸法を別に運ばせると、別のフレームの寸法や別の転送元の寸法と組み合わせた呼び出しが署名の上で成立してしまうためである。
//! バイト列を写し取る局面は`host_bytes`、BGRA並びの入れ替えは`pixel_order`が持つ。
//!
//! 注意: 呼び出し元は、このバッファへのGPU書き込み(コピーコマンド)がフェンス待機で完了済みであることを保証すること。ここでは写像の前の同期を行わない。

mod host_bytes;
mod pixel_order;

use ash::vk;

use super::buffer::読み戻しバッファ;
use super::target::読み戻し対象;
use crate::error::レンダラーError;
use crate::numeric::half_precision::半精度を単精度へ;
use crate::readback_image::{HDR読み戻し画像, 動きベクトル読み戻し画像, 局所可視度読み戻し画像, 深度読み戻し画像, 読み戻し画像};

#[derive(Clone, Copy)]
pub(crate) struct 読み戻し画像の読み出し元<'読み出し> {
    device: &'読み出し ash::Device,
    バッファ: &'読み出し 読み戻しバッファ,
}

impl<'読み出し> 読み戻し画像の読み出し元<'読み出し> {
    /// 前提: バッファの容量は記録した寸法と対象のぶんを満たしており、そこへのコピーはフェンス待機で完了済みである。
    pub(crate) const fn new(device: &'読み出し ash::Device, バッファ: &'読み出し 読み戻しバッファ) -> Self {
        Self { device, バッファ }
    }

    /// 提示画像を8ビット4成分のRGBA並びへ開く。スワップチェーンの形式がBGRA並びのときだけ成分を入れ替える。
    pub(crate) fn try_提示画像として開く(&self, 提示画像の形式: vk::Format) -> Result<読み戻し画像, レンダラーError> {
        let 生データ = self.try_バイト列を写し取る(読み戻し対象::提示画像)?;
        let rgba = if pixel_order::bgra形式か(提示画像の形式) {
            pixel_order::赤と青を入れ替える(&生データ)
        } else {
            生データ
        };
        Ok(読み戻し画像::new(self.寸法().width, self.寸法().height, rgba))
    }

    /// 半精度4成分のバイト列を単精度の成分列へ開く。半精度の意味づけ(非正規化数・無限大・非数)を知るのはGPU境界のこの層だけであり、読み手がもう1つ復号を持つと丸めの食い違いが検収の差に化けるため、開いた形で外へ渡す。
    /// 対象を引数で受けるのは、圧縮前のHDRと今のフレームの色が同じ形式・同じ並びであり、開き方を2つ持つ理由が無いためである。
    pub(crate) fn try_半精度四成分の画像として開く(&self, 対象: 読み戻し対象) -> Result<HDR読み戻し画像, レンダラーError> {
        let 成分 = self.try_半精度の成分列へ開く(対象)?;
        Ok(HDR読み戻し画像::new(self.寸法().width, self.寸法().height, 成分))
    }

    /// 単精度1成分のバイト列を深度の列へ開く。D32_SFLOATのビット列をそのまま単精度として読むだけであり、値を丸め直さない。
    pub(crate) fn try_深度画像として開く(&self) -> Result<深度読み戻し画像, レンダラーError> {
        let 生データ = self.try_バイト列を写し取る(読み戻し対象::最終深度)?;
        let 深度 = 生データ.chunks_exact(4).map(|四つ| f32::from_le_bytes([四つ[0], 四つ[1], 四つ[2], 四つ[3]])).collect();
        Ok(深度読み戻し画像::new(self.寸法().width, self.寸法().height, 深度))
    }

    /// 8ビット無符号正規化4成分のバイト列から第1成分だけを取り出す。4成分なのは記憶画像の必須対応形式の都合であり、局所可視度が乗るのは第1成分だけである。
    pub(crate) fn try_局所可視度の画像として開く(&self) -> Result<局所可視度読み戻し画像, レンダラーError> {
        let 生データ = self.try_バイト列を写し取る(読み戻し対象::局所可視度)?;
        let 符号値 = 生データ.chunks_exact(4).map(|四つ| 四つ[0]).collect();
        Ok(局所可視度読み戻し画像::new(self.寸法().width, self.寸法().height, 符号値))
    }

    /// 半精度2成分のバイト列を単精度の成分列へ開く。並びは画素ごとに横・縦の2つであり、正規化装置座標の差分そのものである。
    pub(crate) fn try_動きベクトルの画像として開く(&self) -> Result<動きベクトル読み戻し画像, レンダラーError> {
        let 成分 = self.try_半精度の成分列へ開く(読み戻し対象::動きベクトル)?;
        Ok(動きベクトル読み戻し画像::new(self.寸法().width, self.寸法().height, 成分))
    }

    fn try_半精度の成分列へ開く(&self, 対象: 読み戻し対象) -> Result<Vec<f32>, レンダラーError> {
        let 生データ = self.try_バイト列を写し取る(対象)?;
        Ok(生データ.chunks_exact(2).map(|対| 半精度を単精度へ(u16::from_le_bytes([対[0], 対[1]]))).collect())
    }

    fn 寸法(&self) -> vk::Extent2D {
        self.バッファ.記録した寸法()
    }

    fn try_バイト列を写し取る(&self, 対象: 読み戻し対象) -> Result<Vec<u8>, レンダラーError> {
        host_bytes::try_読む(self.device, self.バッファ, 対象)
    }
}
