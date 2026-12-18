//! @explain @contract @see 可視判定と個体別LODの選択。毎フレーム、インスタンス群の個体のうちどれをシーンパスと距離区分ごとのシャドウパスが
//! それぞれ描くかをカメラ相対空間の境界の交差で決め、同じ走査で個体ごとのメッシュ詳細段を距離から決める。
//! シーンはカメラ視錐台の平面、影は距離区分ごとの正射影を光空間の直方体として見た区間で別々に判定する。
//! カメラの可視集合を影へ流用してはならない。
//! 判断はファイルにもGPUにも触れず、群の包囲領域による粗い判定を通った群だけを個体の境界球で細かく判定する。
//! 判定は保守的である。誤って描くこと(偽陽性)は許すが、誤って消すこと(偽陰性)は許さない。
//! 参照: `_doc/設計/植生インスタンスと物量計測.md`「可視判定」「個体別LOD」

mod count;
mod error;
mod frustum;
mod plane;
mod selector;
#[path = "visibility/カメラからの距離.rs"]
mod カメラからの距離;
#[path = "visibility/カメラ相対ビュー射影def.rs"]
mod カメラ相対ビュー射影def;
#[path = "visibility/キャスター距離分布def.rs"]
mod キャスター距離分布def;
#[path = "visibility/キャスター距離分布の走査.rs"]
mod キャスター距離分布の走査;
#[path = "visibility/パス判定def.rs"]
mod パス判定def;
#[path = "visibility/個体境界球def.rs"]
mod 個体境界球def;
#[path = "visibility/光空間区間def.rs"]
mod 光空間区間def;
#[path = "visibility/包囲領域の変換.rs"]
mod 包囲領域の変換;
#[path = "visibility/可視パス集合def.rs"]
pub(crate) mod 可視パス集合def;
#[path = "visibility/可視判定と詳細段の選択.rs"]
mod 可視判定と詳細段の選択;
#[path = "visibility/影の視距離def.rs"]
mod 影の視距離def;
#[path = "visibility/群可視材料def.rs"]
mod 群可視材料def;
#[path = "visibility/視錐台と境界の交差判定.rs"]
mod 視錐台と境界の交差判定;
#[path = "visibility/詳細段別の並べ替え.rs"]
mod 詳細段別の並べ替え;
#[path = "visibility/詳細段別の受け皿.rs"]
mod 詳細段別の受け皿;
#[path = "visibility/距離区分別の光空間直方体def.rs"]
mod 距離区分別の光空間直方体def;
#[path = "visibility/距離区分別の判定def.rs"]
mod 距離区分別の判定def;
#[path = "visibility/距離区分別の可視判定def.rs"]
mod 距離区分別の可視判定def;

pub use count::可視判定計数;
pub use error::可視判定材料の生成Error;
pub use frustum::視錐台;
pub use selector::可視個体と段の選別係;
pub use カメラ相対ビュー射影def::カメラ相対ビュー射影;
pub use キャスター距離分布def::キャスター距離分布;
pub use パス判定def::可視判定方式;
pub use 個体境界球def::個体境界球;
pub use 可視判定と詳細段の選択::{個体選択材料, 詳細段選択方式};
pub use 影の視距離def::影の視距離;
pub use 群可視材料def::群可視材料;
pub use 距離区分別の光空間直方体def::距離区分別の光空間直方体;
pub use 距離区分別の可視判定def::距離区分別の可視判定;
