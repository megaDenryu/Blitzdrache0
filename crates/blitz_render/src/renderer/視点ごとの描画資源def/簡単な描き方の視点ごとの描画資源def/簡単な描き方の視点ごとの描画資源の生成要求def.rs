//! @explain 簡単な描き方の視点ごとの描画資源の生成要求。簡単な描き方の視点ごとの描画資源を作るのに要る、レンダラーの共有の資源の借用と最初の寸法と残し方の組である。
//! 借りた視点ごとの描画資源格納先が組み、簡単な描き方の視点ごとの描画資源の`try_new`が受け取る。

use ash::vk;

use crate::extent::シーンの描画寸法;
use crate::renderer::描画段階資源def::描画段階資源;
use crate::renderer::視点ごとの描画資源def::視点の3Dの絵の残し方;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::descriptor::シーンセットレイアウト;
use crate::vulkan::particles::粒子リソース;

/// @explain 簡単な描き方の視点ごとの描画資源を作るのに要る、レンダラーの共有の資源の借用と最初の寸法と残し方。
pub(in crate::renderer) struct 簡単な描き方の視点ごとの描画資源の生成要求<'a> {
    pub(in crate::renderer) 確保係: &'a GPU資源の確保係<'a>,
    pub(in crate::renderer) 寸法: シーンの描画寸法,
    pub(in crate::renderer) 残し方: 視点の3Dの絵の残し方,
    pub(in crate::renderer) 提示画像の形式: vk::Format, // 残しておく3Dの絵の形式
    pub(in crate::renderer) セットレイアウト: &'a シーンセットレイアウト,
    pub(in crate::renderer) 描画段階資源: &'a 描画段階資源,
    pub(in crate::renderer) 粒子: Option<&'a 粒子リソース>,
}
