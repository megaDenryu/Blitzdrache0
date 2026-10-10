//! 遠方環境から導く3つの派生表現のGPU資源一式: 拡散照度の立方体画像・鏡面畳込みの立方体画像・反射率積分表と、
//! それぞれのディスクリプタと生成パイプラインである。生成の手順は`create`、パスの入力の組み立ては`pass_input`が持つ。
//!
//! 遠方環境一式と別の型にするのは、焼き直しの条件が別だからである。拡散と鏡面は遠方環境が焼き直されたときだけ
//! 焼き直せばよく、反射率積分表は大気にも時刻にも依らないため生成時の1度きりである。1つの型へ混ぜると
//! 3つの更新判断が同じ資源の中で絡む。
//!
//! 入力の遠方環境の画像は遠方環境一式が所有し、この型は2次元配列ビューを借りるだけである。
//! 参照: `_doc/設計/放射輝度問い合わせ階層.md`「派生表現(3-Ib)」

#[path = "派生表現の資源/create.rs"]
mod create;
#[path = "派生表現の資源/descriptor.rs"]
mod descriptor;
#[path = "派生表現の資源/descriptors.rs"]
mod descriptors;
#[path = "派生表現の資源/images.rs"]
mod images;
#[path = "派生表現の資源/inputs.rs"]
mod inputs;
#[path = "派生表現の資源/pass.rs"]
pub(crate) mod pass;
#[path = "派生表現の資源/pipelines.rs"]
mod pipelines;
#[path = "派生表現の資源/probe.rs"]
mod probe;
#[path = "派生表現の資源/反射率積分表の画像def.rs"]
mod 反射率積分表の画像def;
#[path = "派生表現の資源/反射率積分表ディスクリプタ.rs"]
mod 反射率積分表ディスクリプタ;
#[path = "派生表現の資源/派生の立方体画像def.rs"]
mod 派生の立方体画像def;
#[path = "派生表現の資源/生成入力.rs"]
mod 生成入力;
#[path = "派生表現の資源/複写パス.rs"]
pub(in crate::vulkan) mod 複写パス;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::遠方環境::derived::{反射率積分表の解像度, 拡散照度の解像度, 鏡面畳込みの解像度};

pub(in crate::vulkan) use create::派生表現の解像度;
pub(crate) use inputs::派生表現の生成入力;
pub(in crate::vulkan) use pipelines::派生表現のシェーダー;
pub(crate) use probe::{try_派生表現をgpuで焼いて読み戻す, 派生表現を焼く条件};
pub(in crate::vulkan) use 反射率積分表の画像def::反射率積分表の画像;
pub(in crate::vulkan) use 派生の立方体画像def::派生の立方体画像;

pub(in crate::vulkan) struct 派生表現の資源 {
    画像: images::派生表現の画像三点,
    ディスクリプタ: descriptors::派生表現のディスクリプタ三点,
    パイプライン: pipelines::派生表現のパイプライン三点,
    解像度: 派生表現の解像度,
}

impl 派生表現の資源 {
    pub(in crate::vulkan) fn try_new(
        確保係: &GPU資源の確保係<'_>, 解像度: 派生表現の解像度, 遠方環境の配列ビュー: vk::ImageView, シェーダー: &派生表現のシェーダー<'_>
    ) -> Result<Self, レンダラーError> {
        create::try_派生表現の資源を生成する(確保係, 解像度, 遠方環境の配列ビュー, シェーダー)
    }

    pub(in crate::vulkan) fn 拡散照度画像(&self) -> &派生の立方体画像 {
        &self.画像.拡散照度
    }

    pub(in crate::vulkan) fn 鏡面畳込み画像(&self) -> &派生の立方体画像 {
        &self.画像.鏡面畳込み
    }

    pub(in crate::vulkan) fn 反射率積分表の画像(&self) -> &反射率積分表の画像 {
        &self.画像.反射率積分表
    }

    /// 鏡面畳込みの段構成。焼く段の列挙と段ごとの粗さがここから決まる。
    pub(in crate::vulkan) fn 鏡面畳込みの解像度(&self) -> 鏡面畳込みの解像度 {
        self.解像度.鏡面畳込み
    }

    pub(in crate::vulkan) fn 拡散照度の解像度(&self) -> 拡散照度の解像度 {
        self.解像度.拡散照度
    }

    pub(in crate::vulkan) fn 反射率積分表の解像度(&self) -> 反射率積分表の解像度 {
        self.解像度.反射率積分表
    }

    /// 前提: レンダラー全体の破棄順は renderer/destroy.rs が持ち、この一式は`描画段階資源`の1段として呼ばれる(GPU待機済み)。
    pub(in crate::vulkan) fn 破棄する(&self, device: &GPUデバイス) {
        self.パイプライン.破棄する(device);
        self.ディスクリプタ.破棄する(device);
        self.画像.破棄する(device);
    }
}
