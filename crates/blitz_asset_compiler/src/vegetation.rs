//! glTFの原型と決定的な配置生成から、インスタンス群を1つ持つチャンクの実行時シーンを焼く。
//! 走査順・混合関数の種・格子の刻みをすべて固定しているため、同じ原型と同じ個体数からは常に同じバイト列を得る。
//! 参照: `_doc/設計/植生インスタンスと物量計測.md`「インスタンス群の表現」

mod bounds;
mod cull_placement;
mod cull_scene;
mod floor_scene;
pub(crate) mod group_object;
mod lod_placement;
mod lod_scene;
mod placement;
mod shadow_range_placement;
mod shadow_range_scene;
mod single_scene;
mod terrain_group;
mod terrain_placement;

pub use terrain_group::同居植生の指定;
#[cfg(test)]
mod vegetation_tests;

use blitz_engine::{アセットID, シーンデータ, チャンク座標};

use crate::assembled_scene::組み立てたシーン;
use crate::compile::コンパイル済みシーン;
use crate::error::アセットのコンパイルError;
use crate::scene_compiler::ソースアセットのコンパイル係;

/// 植生チャンクの描画対象番号。1つのチャンクが1つの群になるため常にこの値である。
const 植生描画対象番号: u64 = 0;

impl ソースアセットのコンパイル係<'_> {
    pub fn try_植生チャンクをコンパイルする(&self, id: &アセットID, 所有チャンク: チャンク座標, 個体数: usize) -> Result<コンパイル済みシーン, アセットのコンパイルError> {
        let 組み立て = self.try_植生チャンクのシーンを組み立てる(id, 所有チャンク, 個体数)?;
        コンパイル済みシーン::try_組み立てたシーンから焼く(組み立て)
    }

    /// 原型のメッシュLOD列とマテリアルはソースglTFが並べた描画対象から取る。群の全個体が共有するマテリアルは
    /// 外側の描画対象データが持つため、原型はメッシュ列だけを持つ。
    fn try_植生チャンクのシーンを組み立てる(&self, id: &アセットID, 所有チャンク: チャンク座標, 個体数: usize) -> Result<組み立てたシーン, アセットのコンパイルError> {
        let 原型ソース = self.try_原型ソースを読み込む(id)?;
        let 配置一覧 = placement::try_calc配置列(個体数)?;
        let 群 = group_object::try_calc群の描画対象(植生描画対象番号, 所有チャンク, 原型ソース.段一覧, 原型ソース.材質集合, 配置一覧)?;
        let シーン = シーンデータ::new(群.描画対象, Vec::new(), 原型ソース.参照ファイル一覧, None, Vec::new());
        Ok(組み立てたシーン::fromシーンと置いた個体の数(シーン, 群.置いた個体の数))
    }
}
