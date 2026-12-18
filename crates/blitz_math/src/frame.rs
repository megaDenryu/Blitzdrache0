//! @explain @see フレーム型: 座標系（空間）を幻影型で区別する位置・変換。
//! 参照: `_doc/計画/ユビキタス言語/共通/数学DDD/確定した語.md`「フレーム型」「幻影型」。

#[path = "frame/direction.rs"]
mod direction;
#[path = "frame/displacement.rs"]
mod displacement;
#[path = "frame/force.rs"]
mod force;
#[path = "frame/impulse.rs"]
mod impulse;
#[path = "frame/position.rs"]
mod position;
#[path = "frame/rotation.rs"]
mod rotation;
#[path = "frame/space.rs"]
mod space;
#[path = "frame/torque.rs"]
mod torque;
#[path = "frame/transform.rs"]
mod transform;
#[path = "frame/trs.rs"]
mod trs;
#[path = "frame/two_tier_position.rs"]
mod two_tier_position;
#[path = "frame/two_tier_position_algebra.rs"]
mod two_tier_position_algebra;
#[path = "frame/two_tier_position_error.rs"]
mod two_tier_position_error;
#[path = "frame/velocity.rs"]
mod velocity;
#[path = "frame/エルミートの重み.rs"]
mod エルミートの重み;
#[path = "frame/エルミート補間の単位化の十分条件.rs"]
mod エルミート補間の単位化の十分条件;
#[path = "frame/カメラ相対位置def.rs"]
mod カメラ相対位置def;
#[path = "frame/クォータニオンの生成error.rs"]
mod クォータニオンの生成error;
#[path = "frame/ベクトル量.rs"]
mod ベクトル量;
#[path = "frame/三成分の接線の生成error.rs"]
mod 三成分の接線の生成error;
#[path = "frame/三成分の補間の計算.rs"]
mod 三成分の補間の計算;
#[path = "frame/位置と変位.rs"]
mod 位置と変位;
#[path = "frame/位置の毎秒の接線def.rs"]
mod 位置の毎秒の接線def;
#[path = "frame/倍率の毎秒の接線def.rs"]
mod 倍率の毎秒の接線def;
#[path = "frame/値の区間の式kind.rs"]
mod 値の区間の式kind;
#[path = "frame/区間の式kind.rs"]
mod 区間の式kind;
#[path = "frame/区間の式の計算error.rs"]
mod 区間の式の計算error;
#[path = "frame/区間内の割合def.rs"]
mod 区間内の割合def;
#[path = "frame/区間内の割合の生成error.rs"]
mod 区間内の割合の生成error;
#[path = "frame/回転の力学.rs"]
mod 回転の力学;
#[cfg(test)]
#[path = "frame/回転の力学tests.rs"]
mod 回転の力学tests;
#[path = "frame/回転の合成.rs"]
mod 回転の合成;
#[path = "frame/回転の角度の組def.rs"]
mod 回転の角度の組def;
#[path = "frame/回転ベクトルdef.rs"]
mod 回転ベクトルdef;
#[path = "frame/回転衝撃def.rs"]
mod 回転衝撃def;
#[path = "frame/変位の代数.rs"]
mod 変位の代数;
#[path = "frame/変換の生成.rs"]
mod 変換の生成;
#[path = "frame/大域ワールド位置def.rs"]
mod 大域ワールド位置def;
#[path = "frame/大域ワールド位置とローカル位置.rs"]
mod 大域ワールド位置とローカル位置;
#[path = "frame/大域ワールド位置と変位.rs"]
mod 大域ワールド位置と変位;
#[path = "frame/射影の量の値域の検査.rs"]
mod 射影の量の値域の検査;
#[path = "frame/射影の量の生成error.rs"]
mod 射影の量の生成error;
#[path = "frame/平行投影の量def.rs"]
mod 平行投影の量def;
#[path = "frame/慣性テンソルdef.rs"]
mod 慣性テンソルdef;
#[path = "frame/方向の代数.rs"]
mod 方向の代数;
#[path = "frame/方向の生成error.rs"]
mod 方向の生成error;
#[path = "frame/毎秒の接線def.rs"]
mod 毎秒の接線def;
#[path = "frame/毎秒の接線の代数.rs"]
mod 毎秒の接線の代数;
#[path = "frame/毎秒の接線の生成error.rs"]
mod 毎秒の接線の生成error;
#[path = "frame/画素内ずらしdef.rs"]
mod 画素内ずらしdef;
#[path = "frame/相手と同じ側へそろえた回転.rs"]
mod 相手と同じ側へそろえた回転;
#[path = "frame/立方体の面の変換の生成.rs"]
mod 立方体の面の変換の生成;
#[path = "frame/符号付きの座標軸def.rs"]
mod 符号付きの座標軸def;
#[path = "frame/縦横比def.rs"]
mod 縦横比def;
#[path = "frame/角の勾配def.rs"]
mod 角の勾配def;
#[path = "frame/角速度def.rs"]
mod 角速度def;
#[path = "frame/軸から求める回転.rs"]
mod 軸から求める回転;
#[path = "frame/軸ごとの倍率def.rs"]
mod 軸ごとの倍率def;
#[path = "frame/軸ごとの倍率の生成error.rs"]
mod 軸ごとの倍率の生成error;
#[path = "frame/軸のまわりの角度と回転の変換.rs"]
mod 軸のまわりの角度と回転の変換;
#[path = "frame/逆慣性テンソルdef.rs"]
mod 逆慣性テンソルdef;
#[path = "frame/透視投影の量def.rs"]
mod 透視投影の量def;
#[path = "frame/面積ベクトルdef.rs"]
mod 面積ベクトルdef;

pub use direction::方向;
pub use displacement::変位;
pub use force::力;
pub use impulse::衝撃;
pub use position::位置;
pub use rotation::クォータニオン;
pub use space::{クリップ, ビュー, ローカル, ワールド, 主軸, 光源クリップ, 点光源の面クリップ, 空間, 部品ローカル, 骨の局所};
pub use torque::回転力;
pub use transform::変換;
pub use two_tier_position::二段の位置;
pub use two_tier_position_error::二段の位置の生成Error;
pub use velocity::速度;
pub use カメラ相対位置def::{カメラ相対位置, 大域ワールド位置の変換Error};
pub use クォータニオンの生成error::クォータニオンの生成Error;
pub use 三成分の接線の生成error::三成分の接線の生成Error;
pub use 位置の毎秒の接線def::位置の毎秒の接線;
pub use 倍率の毎秒の接線def::倍率の毎秒の接線;
pub use 値の区間の式kind::値の区間の式Kind;
pub use 区間の式kind::区間の式Kind;
pub use 区間の式の計算error::区間の式の計算Error;
pub use 区間内の割合def::区間内の割合;
pub use 区間内の割合の生成error::区間内の割合の生成Error;
pub use 回転の角度の組def::回転の角度の組;
pub use 回転ベクトルdef::回転ベクトル;
pub use 回転衝撃def::回転衝撃;
pub use 大域ワールド位置def::大域ワールド位置;
pub use 射影の量の生成error::射影の量の生成Error;
pub use 平行投影の量def::平行投影の量;
pub use 慣性テンソルdef::慣性テンソル;
pub use 方向の生成error::方向の生成Error;
pub use 毎秒の接線def::毎秒の接線;
pub use 毎秒の接線の生成error::毎秒の接線の生成Error;
pub use 画素内ずらしdef::{画素内ずらし, 画素内ずらしの生成Error};
pub use 符号付きの座標軸def::符号付きの座標軸;
pub use 縦横比def::縦横比;
pub use 角の勾配def::角の勾配;
pub use 角速度def::角速度;
pub use 軸ごとの倍率def::軸ごとの倍率;
pub use 軸ごとの倍率の生成error::軸ごとの倍率の生成Error;
pub use 逆慣性テンソルdef::逆慣性テンソル;
pub use 透視投影の量def::透視投影の量;
pub use 面積ベクトルdef::面積ベクトル;
