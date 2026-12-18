//! @explain @contract @see @purpose そのフレームに描く個体の添字をパス別・詳細段別の区間へ並べたストレージバッファ。シーンとシャドウの両方の頂点シェーダーが
//! これを参照する。進行中フレームごとに1本を持ち、束の読込時に容量ぶんを一度だけ確保する。
//! 可視判定の結果や詳細段の選択が変わってもGPU確保は起こらず、毎フレーム行うのは書き込みだけである
//! (参照: `_doc/設計/植生インスタンスと物量計測.md`「描画発行」)。
//! 1個体はシーンの区間と距離区分ごとの区間へ最大でパス数ぶん現れるため、書き込む列の長さは個体数と一致せず、
//! フレームごとに容量までのあいだで変わる。
//! 注意: 確保時に書く恒等の列は一度も書き換えられていないことが前提である。ある描画対象が可視個体選択を持つフレームと
//! 持たないフレームを行き来すると、選択を持たないフレームで前のフレームの並べ替えた列を読んでしまう。
//! インスタンス群は可視判定と詳細段選択の入切によらず毎フレーム選択を受け取り、通常メッシュと地形は一度も受け取らないため、
//! この前提が保たれている。
//! 前提: 個体数は1以上である(描画対象素材の個体変換列が非空であることによる)。
//! `容量件数`は個体数とパス数の積であり、書き込みの側はこれを超えないことだけを確認する。
//! 確保と破棄はこのファイル、容量と初期の中身は`capacity`、ディスクリプタが結ぶ参照は`reference`、毎フレームの書き込みは`write`にある。

#[path = "可視id列バッファ/capacity.rs"]
mod capacity;
#[path = "可視id列バッファ/reference.rs"]
mod reference;
#[path = "可視id列バッファ/write.rs"]
mod write;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::{GPU資源の確保係, フレームスロットごとのバッファ};
use crate::vulkan::gpuデバイス::GPUデバイス;

pub(crate) use reference::可視ID列参照;

/// @coupled 可視ID1件のバイト長。シェーダーの`StructuredBuffer<uint>`の1要素と一致する。
pub(crate) const 可視IDバイト長: usize = 4;

pub(crate) struct 可視ID列バッファ {
    スロットごとのバッファ: フレームスロットごとのバッファ,
    範囲: vk::DeviceSize,
    容量件数: usize, // 書き込める可視IDの件数
}

impl 可視ID列バッファ {
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, 個体数: u32) -> Result<Self, レンダラーError> {
        let 初期バイト列 = capacity::初期バイト列を作る(個体数);
        let スロットごとのバッファ = フレームスロットごとのバッファ::try_確保して書き込む(確保係, &初期バイト列, vk::BufferUsageFlags::STORAGE_BUFFER)?;
        let 範囲 = u64::try_from(初期バイト列.len()).unwrap_or_else(|_| panic!("可視ID列のバイト長がu64に収まらない"));
        Ok(Self {
            スロットごとのバッファ,
            範囲,
            容量件数: capacity::calc容量件数(個体数),
        })
    }

    pub(crate) fn 参照(&self) -> 可視ID列参照 {
        可視ID列参照::new(self.スロットごとのバッファ.全スロットのバッファ(), self.範囲)
    }

    /// @contract 前提: 呼び出し元がGPU側の使用完了を保証する。
    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        self.スロットごとのバッファ.破棄する(device);
    }
}
