//! @explain @purpose @see 局所可視性補正の資源一式。担当するのは、世界の宣言(`crate::局所可視性補正::局所可視性の描画設定`)をGPUの資源へ落とし、毎フレームのパスが要るハンドルと定数を1つの入力へまとめることである。
//! 視点ごとに持つのは画像とセットだけである。パイプラインは全視点で共有し、レンダラーが`局所可視性の映し方ごとのパイプライン`として持つ。視点の中間画像の寸法が変わるたびにパイプラインを作り直さないためである。
//!
//! 拡散間接方式が環境のみの世界でも資源を作るのは、作るかどうかを方式で分けると照明問い合わせのセット(set3)の形が世界ごとに変わり、束縛の一致条件が1つ増えるためである。環境のみの世界では遮蔽なしの符号値だけを持つ画像が結ばれ、掛け算が拡散間接照度を1ビットも変えない。パスを積むかどうかだけが方式で分かれる。
//! 参照: `_doc/設計/放射輝度問い合わせ階層.md`「IIaの実装設計」

#[path = "局所可視性の資源def/bind.rs"]
mod bind;
#[path = "局所可視性の資源def/descriptor.rs"]
mod descriptor;
#[path = "局所可視性の資源def/fill.rs"]
mod fill;
#[path = "局所可視性の資源def/images.rs"]
mod images;
#[path = "局所可視性の資源def/input.rs"]
mod input;
#[path = "局所可視性の資源def/pipelines.rs"]
mod pipelines;
#[path = "局所可視性の資源def/setting.rs"]
pub(crate) mod setting;
#[path = "局所可視性の資源def/映し方ごとのパイプラインdef.rs"]
mod 映し方ごとのパイプラインdef;

pub(crate) use input::局所可視性描画入力;
pub(crate) use 映し方ごとのパイプラインdef::局所可視性の映し方ごとのパイプライン;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::transfer::転送実行環境;
use crate::局所可視性補正::局所可視性の描画設定;

pub(crate) struct 局所可視性の資源 {
    画像組: images::局所可視度の画像組,
    ディスクリプタ: descriptor::局所可視性のディスクリプタ,
    描画設定: 局所可視性の描画設定,
}

impl 局所可視性の資源 {
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, 転送環境: &転送実行環境, 描画設定: 局所可視性の描画設定, 画面: 画面の入力) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let 画像組 = images::局所可視度の画像組::try_new(確保係, 画面.寸法)?;
        let 一式 = try_組み上げる(device, 描画設定, 画像組)?;
        if let Err(エラー) = fill::try_一定の符号値で埋める(転送環境, &一式.画像組, 描画設定.埋める符号値()) {
            一式.破棄する(device);
            return Err(エラー);
        }
        一式.資源を束縛する(device, 画面.深度ビュー);
        Ok(一式)
    }

    /// @explain 遮蔽の標本化と両側ぼかしをそのフレームへ積むか。判断は描画設定が持つ。
    pub(crate) fn パスを積むか(&self) -> bool {
        self.描画設定.パスを積むか()
    }

    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        self.ディスクリプタ.破棄する(device);
        self.画像組.破棄する(device);
    }
}

/// @explain @contract 生成のときと寸法へ追従したときで別々になりうる値をまとめた入力。画面寸法と深度のビューは必ず同じ世代のものである。
#[derive(Clone, Copy)]
pub(crate) struct 画面の入力 {
    pub(crate) 寸法: vk::Extent2D,
    pub(crate) 深度ビュー: vk::ImageView,
}

/// @explain 確保済みの画像組へディスクリプタを足す。失敗したら受け取った画像組まで片付ける。
fn try_組み上げる(device: &GPUデバイス, 描画設定: 局所可視性の描画設定, 画像組: images::局所可視度の画像組) -> Result<局所可視性の資源, レンダラーError> {
    match descriptor::局所可視性のディスクリプタ::try_new(device) {
        Ok(ディスクリプタ) => Ok(局所可視性の資源 {
            画像組, ディスクリプタ, 描画設定
        }),
        Err(エラー) => {
            画像組.破棄する(device);
            Err(エラー)
        }
    }
}
