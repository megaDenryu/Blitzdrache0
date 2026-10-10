//! 布バッファの生成手順。途中失敗時は確保済みを巻き戻す(skinningのbuffers/createと同じ台帳を使う)。
//! 粒子とラグランジュ乗数に転送元の用途を足すのは、CPUの参照計算との突き合わせがこの2本を読み戻すためである。
//! 目標拘束の3本(引数・目標位置・更新対応)の生成は`target_buffers`が持つ。曲げ拘束の引数は0本でも0バイトの確保がVulkanの契約違反のため、読まれない1件ぶんのダミーを置く。

mod input_buffers;
mod target_buffers;

use ash::vk;

use super::布バッファ;
use crate::cloth_material::布素材;
use crate::error::レンダラーError;
use crate::vulkan::allocator::巻き戻せる確保の台帳;
use crate::vulkan::transfer::ステージング経由の転送係;

use super::super::params;

const セル総数: u64 = 32 * 32 * 32;
const セル容量: u64 = 8;
const 曲げ拘束1件のダミーのバイト数: usize = 24;

impl 布バッファ {
    pub(in crate::vulkan::cloth) fn try_new(転送係: ステージング経由の転送係<'_>, 素材: &布素材) -> Result<Self, レンダラーError> {
        let 確保係 = 転送係.確保係();
        let mut 台帳 = 巻き戻せる確保の台帳::始める(確保係);
        let 粒子数 = u64::from(素材.粒子数);
        let ストレージ = vk::BufferUsageFlags::STORAGE_BUFFER;
        let 読み戻せるストレージ = ストレージ | vk::BufferUsageFlags::TRANSFER_SRC;

        let 粒子 = 台帳.try_積む(転送係.try_データからデバイスローカルバッファを確保する(&素材.粒子バイト列, 読み戻せるストレージ))?;
        let 前位置 = 台帳.try_積む(確保係.try_デバイスローカルバッファを確保する(粒子数 * 16, ストレージ))?;
        let 拘束の引数 = 台帳.try_積む(転送係.try_データからデバイスローカルバッファを確保する(&素材.拘束の引数バイト列, ストレージ))?;
        let ラグランジュ乗数 = 台帳.try_積む(転送係.try_データからデバイスローカルバッファを確保する(&素材.ラグランジュ乗数の初期バイト列, 読み戻せるストレージ))?;
        let セルカウント = 台帳.try_積む(確保係.try_デバイスローカルバッファを確保する(セル総数 * 4, ストレージ))?;
        let セル格納 = 台帳.try_積む(確保係.try_デバイスローカルバッファを確保する(セル総数 * セル容量 * 4, ストレージ))?;
        let 布頂点 = 台帳.try_積む(確保係.try_デバイスローカルバッファを確保する(粒子数 * 48, ストレージ | vk::BufferUsageFlags::VERTEX_BUFFER))?;

        let インデックス = input_buffers::try_布の描画インデックスのバッファを生成する(&mut 台帳, 転送係, 素材)?;
        let 目標 = target_buffers::try_目標拘束のバッファを生成する(&mut 台帳, 転送係, 素材, ストレージ)?;
        let 曲げ拘束の引数 = 台帳.try_積む(転送係.try_データからデバイスローカルバッファを確保する(&target_buffers::ダミーで埋める(&素材.曲げ拘束の引数バイト列, 曲げ拘束1件のダミーのバイト数), ストレージ))?;

        let 介入初期値 = vec![0u8; usize::try_from(params::介入上限件数).unwrap_or_else(|_| panic!("介入上限件数がusizeに収まらない")) * 32];
        let 介入一覧 = 台帳.try_フレームスロットごとに積む(確保係.try_フレームスロットごとのホスト可視バッファを確保して書き込む(&介入初期値, ストレージ))?;
        let 定数一覧 = 台帳.try_フレームスロットごとに積む(確保係.try_フレームスロットごとのホスト可視バッファを確保して書き込む(&[0u8; params::バイト長], vk::BufferUsageFlags::UNIFORM_BUFFER))?;

        Ok(Self {
            粒子,
            前位置,
            拘束の引数,
            ラグランジュ乗数,
            セルカウント,
            セル格納,
            布頂点,
            インデックス,
            目標拘束の引数: 目標.引数,
            目標位置: 目標.目標位置,
            目標の更新対応: 目標.更新対応,
            曲げ拘束の引数,
            介入一覧,
            定数一覧,
        })
    }
}
