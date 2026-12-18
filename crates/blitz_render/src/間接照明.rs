//! @explain @purpose @coupled @see 間接照明の供給元の選択に属する公開の面。担当するのは「世界が選んだ供給元の契約」「その契約が成立しない
//! ときの失敗」「そのフレームで何を焼くかの計画と本数」を外へ出すことである。
//!
//! 遠方環境の配下でなくここへ置くのは、契約の選択肢が定数近似も含み、遠方環境だけの概念ではないためである。
//! GPU側の`vulkan::遠方環境の照明資源`(遠方環境と派生表現の資源)と名前を対応させ、CPU側の間接照明の方式と
//! GPU側の現物が同じ語で辿れるようにする。
//! 参照: `_doc/設計/放射輝度問い合わせ階層.md`「世界の間接照明の方式と契約の2つの選択肢(3-Ic)」

#[path = "間接照明/bake_record.rs"]
mod bake_record;
#[path = "間接照明/contract.rs"]
mod contract;
#[path = "間接照明/error.rs"]
mod error;
#[path = "間接照明/契約別のシーン描画シェーダーdef.rs"]
mod 契約別のシーン描画シェーダーdef;
#[path = "間接照明/契約別の描画シェーダーdef.rs"]
mod 契約別の描画シェーダーdef;
#[path = "間接照明/焼き上げの計画def.rs"]
mod 焼き上げの計画def;
#[path = "間接照明/焼き上げ本数の見込みdef.rs"]
mod 焼き上げ本数の見込みdef;
#[path = "間接照明/間接照明error.rs"]
mod 間接照明error;
#[path = "間接照明/間接照明入力不一致error.rs"]
mod 間接照明入力不一致error;

pub use bake_record::焼き始めの記録;
pub use contract::照明問い合わせ契約;
pub use error::間接照明契約Error;
pub(crate) use 契約別のシーン描画シェーダーdef::材質変種別の画素段;
pub use 契約別のシーン描画シェーダーdef::{契約と材質変種ごとの画素段, 契約別のシーン描画シェーダー};
pub use 契約別の描画シェーダーdef::契約別の描画シェーダー;
pub use 焼き上げの計画def::焼き上げの計画;
pub use 焼き上げ本数の見込みdef::焼き上げ本数の見込み;
pub use 間接照明error::間接照明Error;
pub use 間接照明入力不一致error::間接照明入力不一致Error;
