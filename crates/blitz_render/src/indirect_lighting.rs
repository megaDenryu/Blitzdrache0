//! 間接照明の供給元の選択に属する公開の面。担当するのは「世界が選んだ供給元の契約」「その契約が成立しない
//! ときの失敗」「そのフレームで何を焼くかの計画と本数」を外へ出すことである。
//!
//! 遠方環境の配下でなくここへ置くのは、契約の選択肢が定数近似も含み、遠方環境だけの概念ではないためである。
//! GPU側の`vulkan::indirect_lighting`(遠方環境と派生表現の資源)と名前を対応させ、CPU側の間接照明の方式と
//! GPU側の現物が同じ語で辿れるようにする。
//! 参照: `_doc/設計/放射輝度問い合わせ階層.md`「世界の間接照明の方式と契約の2つの選択肢(3-Ic)」

mod bake_forecast;
mod bake_plan;
mod bake_record;
mod contract;
mod contract_shaders;
mod error;
mod input_error;
mod layer_error;
mod scene_contract_shaders;

pub use bake_forecast::焼き上げ本数の見込み;
pub use bake_plan::焼き上げの計画;
pub use bake_record::焼き始めの記録;
pub use contract::照明問い合わせ契約;
pub use contract_shaders::契約別の描画シェーダー;
pub use error::間接照明契約Error;
pub use input_error::間接照明入力不一致Error;
pub use layer_error::間接照明Error;
pub(crate) use scene_contract_shaders::材質変種別の画素段;
pub use scene_contract_shaders::{契約と材質変種ごとの画素段, 契約別のシーン描画シェーダー};
