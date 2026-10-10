//! ポスト処理の処理位置(`光のにじみと明るさの圧縮`)の資源一式(判断38・39・41): HDR中間画像・光のにじみピラミッド・光のにじみ一式・明るさの圧縮一式・自動露出一式。
//! この5つはフレーム構成にポスト処理の処理位置があるときだけ同時に存在し、一部だけが存在する状態を持たないため、
//! 5つの`Option`を並べる代わりに1つの型へまとめて有無を束ねる。保持側は`Option<ポスト処理の資源>`を1つ持つ。
//! 自動露出をここへ入れるのは、集計が読むのが明るさの圧縮前のHDR中間画像であり、更新した露出状態を読むのが明るさの圧縮だからである。
//! 生成手順は`create`、シーンの描画寸法の変更への追従は`resize`、フレーム入力への平坦化は`inputs`にある。

#[path = "後処理の資源/create.rs"]
mod create;
#[path = "後処理の資源/inputs.rs"]
mod inputs;
#[path = "後処理の資源/resize.rs"]
mod resize;
#[path = "後処理の資源/寸法付きの画像.rs"]
mod 寸法付きの画像;

pub(crate) use inputs::ポスト描画入力;

use ash::vk;

use crate::error::レンダラーError;
use crate::shader_bundle::シェーダー束;
use crate::vulkan::bloom::光のにじみの資源;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::hdrターゲット::HDRターゲット;
use crate::vulkan::tonemap::明るさの圧縮の資源;
use crate::vulkan::transfer::ステージング経由の転送係;
use crate::vulkan::光のにじみピラミッド::光のにじみピラミッド;
use crate::vulkan::自動露出の資源::自動露出の資源;
use crate::自動露出::自動露出の設定;

pub(crate) struct ポスト処理の資源 {
    hdrターゲット: HDRターゲット,
    光のにじみピラミッド: 光のにじみピラミッド,
    光のにじみ: 光のにじみの資源,
    明るさの圧縮: 明るさの圧縮の資源,
    自動露出: 自動露出の資源,
}

impl ポスト処理の資源 {
    pub(crate) fn try_new(
        転送係: ステージング経由の転送係<'_>, スワップチェーン画像形式: vk::Format, 寸法: vk::Extent2D, シェーダー: &シェーダー束, 自動露出の設定: 自動露出の設定
    ) -> Result<Self, レンダラーError> {
        create::生成材料 {
            転送係,
            スワップチェーン画像形式,
            寸法,
            シェーダー,
            自動露出の設定,
        }
        .try_intoポスト処理の資源()
    }

    /// GPU上の自動露出の中身を検収へ渡す。前提: 呼び出し元がGPUの全作業完了を待ってから呼ぶ。
    pub(crate) fn try_自動露出の観測を読み戻す(&self, 転送係: ステージング経由の転送係<'_>) -> Result<crate::自動露出::自動露出の観測, レンダラーError> {
        self.自動露出.try_観測を読み戻す(転送係)
    }

    /// 読み手である明るさの圧縮・光のにじみのパイプラインとディスクリプタを先に、読まれる側の画像を後に破棄する。
    /// 前提: レンダラー全体の破棄順は renderer/destroy.rs が持ち、この束はその1段として呼ばれる(GPU待機済み)。
    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        self.自動露出.破棄する(device);
        self.明るさの圧縮.破棄する(device);
        self.光のにじみ.破棄する(device);
        self.光のにじみピラミッド.破棄する(device);
        self.hdrターゲット.破棄する(device);
    }
}
