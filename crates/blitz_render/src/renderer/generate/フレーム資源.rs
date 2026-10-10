//! 提示側の資源の生成後に組み立てる残り資源の束。組み立て手順は
//! `generate_resources::組み立てる` が担う。

use crate::renderer::シーン描画資源def::シーン描画資源;
use crate::renderer::フレーム進行def::フレーム進行;
use crate::renderer::描画段階資源def::描画段階資源;
use crate::vulkan;

pub(super) struct フレーム資源 {
    pub(super) 影の資源: vulkan::影の資源の組::影の資源の組,
    pub(super) 転送環境: vulkan::transfer::転送実行環境,
    pub(super) シーン描画資源: シーン描画資源,
    pub(super) 材質資源表: vulkan::材質資源表::材質資源表,
    pub(super) シェーダー定数: vulkan::uniform::フレームシェーダー定数,
    pub(super) セットレイアウト: vulkan::descriptor::シーンセットレイアウト,
    pub(super) 共有ディスクリプタ: vulkan::descriptor::共有ディスクリプタセット,
    pub(super) 照明問い合わせ: vulkan::照明問い合わせ資源::照明問い合わせ資源束,
    pub(super) フレーム進行: フレーム進行,
    pub(super) 描画段階資源: 描画段階資源,
    pub(super) パイプライン台帳: vulkan::パイプライン台帳::材質描画族パイプライン台帳,
    pub(super) 粒子: Option<vulkan::particles::粒子リソース>,
    pub(super) gpu計測: Option<vulkan::パス別gpu計測::パス別GPU計測>,
    pub(super) ui一式: vulkan::ui::UIリソース,
    pub(super) スキンと布: crate::renderer::描画対象に付けたスキンと布,
    pub(super) シーンの描画寸法の中間画像: crate::renderer::シーンの描画寸法の中間画像,
}
