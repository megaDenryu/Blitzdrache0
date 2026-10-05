//! 描画対象へ付けたスキンと布のGPU資源と、それを作るときに使う材料(スキニングと布のシェーダー・シーンの色の形式)。
//!
//! 付ける材料をこの型が生成のときから持つのは、スキンと布を描画束の追加のときに作るためである。束を追加するのは
//! レンダラーを作り終えた後であり、そのときシェーダー束はもう残っていない。
//! スキンは付けた描画対象(`描画束の中の対象`)を一緒に持ち、作業領域の充填がその1つの描画対象の頂点だけを差し替える。
//! 描画シーン素材から資源を作る局面は`描画シーン素材からの作成`にある。

#[path = "描画対象に付けたスキンと布の定義/描画シーン素材からの作成.rs"]
mod 描画シーン素材からの作成;

use ash::vk;

use crate::cloth_shader_set::布シェーダー一式;
use crate::compute_shader::コンピュートシェーダー;
use crate::draw_bundle_id::{描画束ID, 描画束の中の対象};
use crate::shader_bundle::シェーダー束;
use crate::vulkan;
use crate::vulkan::skinning::スキニング一式;
use crate::vulkan::tracked_device::GPUデバイス;

pub(in crate::renderer) use 描画シーン素材からの作成::付ける資源の材料;

/// 描画対象へ付けたスキンと布と、付けるときに使う材料。どちらも付けていないあいだはGPU資源を1つも持たない。
pub(in crate::renderer) struct 描画対象に付けたスキンと布 {
    スキニングのシェーダー: コンピュートシェーダー,
    布のシェーダー: 布シェーダー一式,
    シーンカラー形式: vk::Format, // 布をシーンへ描くパイプラインの色の形式。生成のときに描画先の構成から決まる
    スキン: Option<付けたスキン>,
    布: Option<vulkan::cloth::布一式>,
}

/// 1つの描画対象へ付けたスキニングの資源と、その描画対象。
pub(in crate::renderer) struct 付けたスキン {
    対象: 描画束の中の対象,
    一式: スキニング一式,
}

/// 作ったがまだレンダラーへ付けていないスキンと布。束の追加が途中で落ちたときに、付けずに破棄する。
pub(in crate::renderer) struct 付ける前のスキンと布 {
    スキン: Option<付けたスキン>,
    布: Option<vulkan::cloth::布一式>,
}

/// スキン済み頂点バッファで頂点を差し替える1つの描画対象と、そのバッファ。
#[derive(Clone, Copy)]
pub(in crate::renderer) struct スキン済み頂点の差し替え先 {
    pub(in crate::renderer) 対象: 描画束の中の対象,
    pub(in crate::renderer) バッファ: vk::Buffer,
}

impl 描画対象に付けたスキンと布 {
    /// スキンも布も付けていない状態を作る。シェーダー束からはスキニングと布のシェーダーだけを写して持つ。
    pub(in crate::renderer) fn 生成する(シェーダー: &シェーダー束, シーンカラー形式: vk::Format) -> Self {
        Self {
            スキニングのシェーダー: シェーダー.スキニング.clone(),
            布のシェーダー: シェーダー.布.clone(),
            シーンカラー形式,
            スキン: None,
            布: None,
        }
    }

    /// 作ったスキンと布を付ける。前提: `描画シーン素材から作る`が、付いているものと重ならないことを確かめている。
    pub(in crate::renderer) fn 付ける(&mut self, 作ったもの: 付ける前のスキンと布) {
        if 作ったもの.スキン.is_some() {
            self.スキン = 作ったもの.スキン;
        }
        if 作ったもの.布.is_some() {
            self.布 = 作ったもの.布;
        }
    }

    pub(in crate::renderer) fn スキン済み頂点の差し替え先(&self) -> Option<スキン済み頂点の差し替え先> {
        self.スキン.as_ref().map(|付けた| スキン済み頂点の差し替え先 {
            対象: 付けた.対象,
            バッファ: 付けた.一式.出力バッファ(),
        })
    }

    pub(in crate::renderer) fn スキニング(&self) -> Option<&スキニング一式> {
        self.スキン.as_ref().map(|付けた| &付けた.一式)
    }

    pub(in crate::renderer) fn 布(&self) -> Option<&vulkan::cloth::布一式> {
        self.布.as_ref()
    }

    /// その番号の描画束の描画対象へスキンを付けているか。スキンを付けた束は差し替えられない。
    pub(in crate::renderer) fn 描画束へスキンを付けているか(&self, 束id: 描画束ID) -> bool {
        self.スキン.as_ref().is_some_and(|付けた| 付けた.対象.束id() == 束id)
    }

    /// 前提: GPUの全作業の完了を待ってから呼ぶ。付けた束を解除しても、スキンと布はレンダラーを破棄するまで残る。
    pub(in crate::renderer) fn 破棄する(&self, device: &GPUデバイス) {
        if let Some(付けた) = &self.スキン {
            付けた.一式.破棄する(device);
        }
        if let Some(布) = &self.布 {
            布.破棄する(device);
        }
    }
}

impl 付ける前のスキンと布 {
    /// 前提: まだ1度も描いていない資源であるため、GPUの完了を待たずに破棄できる。
    pub(in crate::renderer) fn 付けずに破棄する(&self, device: &GPUデバイス) {
        if let Some(付けた) = &self.スキン {
            付けた.一式.破棄する(device);
        }
        if let Some(布) = &self.布 {
            布.破棄する(device);
        }
    }
}
