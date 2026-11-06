//! 提示側の資源の生成後に組み立てる残り資源の束。組み立て手順は
//! `フレーム資源の組み立て::組み立てる` が担う。
//! 描画束置き場と全視点で共有する描画資源は、束ねる段(`フレーム資源の組み立て::bundle`)で組み立て済みの値にしてから運ぶ。

use crate::renderer::フレーム進行def::フレーム進行;
use crate::renderer::全視点で共有する描画資源def::全視点で共有する描画資源;
use crate::renderer::視点ごとの描画資源の表def::視点ごとの描画資源の生成材料;
use crate::vulkan;

pub(super) struct フレーム資源 {
    pub(super) 共有の描画資源: 全視点で共有する描画資源,
    pub(super) 転送環境: vulkan::transfer::転送実行環境,
    pub(super) フレーム進行: フレーム進行,
    pub(super) gpu計測: Option<vulkan::パス別gpu計測::パス別GPU計測>,
    pub(super) uiリソース: vulkan::ui::UIリソース,
    pub(super) 視点の生成材料: 視点ごとの描画資源の生成材料,
}
