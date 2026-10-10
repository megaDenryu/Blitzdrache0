//! 個体別LODの検収用シーンを焼く入口。担当するのは「どの配置で焼くか」の選択だけであり、
//! 配置の座標は`lod_placement`が、群の組み立ては`group_object`が持つ。
//! 床を同居させないのは、この検収が原型の段ごとのジオメトリの違いを背景色との差で数えるためであり、
//! 受け手の床があると個体と床の明度が並んで判定の境目が曖昧になる。
//! 参照: `_doc/設計/植生インスタンスと物量計測.md`「段階導入」

use blitz_engine::{アセットID, シーンデータ, チャンク座標};

use super::{group_object, lod_placement};
use crate::assembled_scene::組み立てたシーン;
use crate::compile::コンパイル済みシーン;
use crate::error::アセットのコンパイルError;
use crate::scene_compiler::ソースアセットのコンパイル係;

/// この世界のチャンクは群1つだけを持つ。
const 群の描画対象番号: u64 = 0;

impl ソースアセットのコンパイル係<'_> {
    pub fn try_植生詳細段シーンをコンパイルする(&self, id: &アセットID, 所有チャンク: チャンク座標) -> Result<コンパイル済みシーン, アセットのコンパイルError> {
        let 組み立て = self.try_植生詳細段のシーンを組み立てる(id, 所有チャンク)?;
        コンパイル済みシーン::try_組み立てたシーンから焼く(組み立て)
    }

    fn try_植生詳細段のシーンを組み立てる(&self, id: &アセットID, 所有チャンク: チャンク座標) -> Result<組み立てたシーン, アセットのコンパイルError> {
        let 原型ソース = self.try_原型ソースを読み込む(id)?;
        let 群 = group_object::try_calc群の描画対象(群の描画対象番号, 所有チャンク, 原型ソース.段一覧, 原型ソース.材質集合, lod_placement::try_calc配置列()?)?;
        let シーン = シーンデータ::new(群.描画対象, Vec::new(), 原型ソース.参照ファイル一覧, None, Vec::new());
        Ok(組み立てたシーン::fromシーンと置いた個体の数(シーン, 群.置いた個体の数))
    }
}
