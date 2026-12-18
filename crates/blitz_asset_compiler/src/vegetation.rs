//! @purpose @contract @see glTFの原型と決定的な配置生成から、インスタンス群を1つ持つチャンクの実行時シーンを焼く。
//! 走査順・混合関数の種・格子の刻みをすべて固定しているため、同じ原型と同じ個体数からは常に同じバイト列を得る。
//! 参照: `_doc/設計/植生インスタンスと物量計測.md`「インスタンス群の表現」

mod bounds;
mod placement;
#[path = "vegetation/個体1体の検収の配置.rs"]
mod 個体1体の検収の配置;
#[path = "vegetation/個体詳細段の検収の配置.rs"]
mod 個体詳細段の検収の配置;
#[path = "vegetation/可視判定の検収の配置.rs"]
mod 可視判定の検収の配置;
#[path = "vegetation/地形同居の群def.rs"]
mod 地形同居の群def;
#[path = "vegetation/地形同居の配置.rs"]
mod 地形同居の配置;
#[path = "vegetation/床のシーン.rs"]
mod 床のシーン;
#[path = "vegetation/植生の世界kind.rs"]
mod 植生の世界kind;
#[path = "vegetation/群の描画対象.rs"]
pub(crate) mod 群の描画対象;

pub use 地形同居の群def::同居植生の指定;
pub use 植生の世界kind::植生の世界Kind;

use blitz_engine::{アセットID, シーンデータ, チャンク座標};

use crate::compile::コンパイル済みシーン;
use crate::error::アセットのコンパイルError;
use crate::ソースアセットのコンパイル係def::ソースアセットのコンパイル係;
use crate::組み立てたシーンdef::組み立てたシーン;
use 床のシーン::{calc床の描画対象, 群の描画対象番号};
use 群の描画対象::原型1つ分の群;

impl ソースアセットのコンパイル係<'_> {
    /// @explain 原型を読み、世界の種類が決める配置列で群を1つ作り、世界の種類が床を敷くなら影を受ける床を同じチャンクへ足して焼く。
    /// 原型のメッシュLOD列とマテリアルはソースglTFが並べた描画対象から取る。群の全個体が共有するマテリアルは
    /// 外側の描画対象データが持つため、原型はメッシュ列だけを持つ。
    pub fn try_植生の世界をコンパイルする(&self, id: &アセットID, 所有チャンク: チャンク座標, 世界: 植生の世界Kind) -> Result<コンパイル済みシーン, アセットのコンパイルError> {
        let 原型ソース = self.読み込み係().try_原型ソースを読み込む(id)?;
        let 配置一覧 = 世界.try_配置列を作る()?;
        let 床 = 世界.床を敷くか().then(|| calc床の描画対象(&原型ソース, 所有チャンク));
        let 群 = 原型1つ分の群::try_from原型ソース(原型ソース, 群の描画対象番号, 所有チャンク, 配置一覧)?;
        let シーン = シーンデータ::new(群.描画対象, 床.into_iter().collect(), 群.参照ファイル一覧, None, Vec::new());
        コンパイル済みシーン::try_組み立てたシーンから焼く(組み立てたシーン::fromシーンと置いた個体の数(シーン, 群.置いた個体の数))
    }
}
