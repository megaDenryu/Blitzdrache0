//! @explain スキニングバッファの生成手順。途中失敗時は確保済みのバッファを台帳で巻き戻す。

#[path = "create/属性のバイト列.rs"]
mod 属性のバイト列;

use ash::vk;

use self::属性のバイト列::to属性のバイト列;
use super::スキニングバッファ;
use crate::error::レンダラーError;
use crate::vertex::頂点;
use crate::vulkan::allocator::{フレームスロットごとのバッファ, 確保を巻き戻せる台帳};
use crate::vulkan::geometry::bytes;
use crate::vulkan::transfer::ステージング経由の転送係;
use crate::スキンメッシュ素材def::スキンメッシュ素材;

const 行列バイト長: usize = 64;

impl スキニングバッファ {
    pub(in crate::vulkan::skinning) fn try_new(転送係: ステージング経由の転送係<'_>, 頂点一覧: &[頂点], 素材: &スキンメッシュ素材) -> Result<Self, レンダラーError> {
        let 確保係 = 転送係.確保係();
        let mut 台帳 = 確保を巻き戻せる台帳::始める(確保係);

        let 頂点バイト列 = bytes::to頂点のバイト列(頂点一覧);
        let レスト頂点 = 台帳.try_積む(転送係.try_データからデバイスローカルバッファを確保する(&頂点バイト列, vk::BufferUsageFlags::STORAGE_BUFFER))?;

        let 属性バイト列 = to属性のバイト列(素材);
        let 属性 = 台帳.try_積む(転送係.try_データからデバイスローカルバッファを確保する(&属性バイト列, vk::BufferUsageFlags::STORAGE_BUFFER))?;

        let 行列初期値 = vec![0u8; 素材.ジョイント数() * 行列バイト長];
        let 行列一覧 = 台帳.try_フレームスロットごとに積む(フレームスロットごとのバッファ::try_確保して書き込む(確保係, &行列初期値, vk::BufferUsageFlags::STORAGE_BUFFER))?;

        // @coupled @explain スキン済み頂点: コンピュートが書き、シーン/シャドウが頂点入力として読む(判断44の合流点)。
        let 出力サイズ = u64::try_from(頂点バイト列.len()).unwrap_or_else(|_| panic!("出力バッファ長がu64に収まらない"));
        let 出力 = 台帳.try_積む(確保係.try_デバイスローカルバッファを確保する(出力サイズ, vk::BufferUsageFlags::STORAGE_BUFFER | vk::BufferUsageFlags::VERTEX_BUFFER))?;

        Ok(Self { レスト頂点, 属性, 行列一覧, 出力 })
    }
}
