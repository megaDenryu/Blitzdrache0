//! @explain @see @contract 箱のメッシュ: 元の形の層の形の1つである箱の寸法と、その箱の寸法と層の識別子から表面のメッシュを作る計算を持つ。
//! 箱は中心を原点に置き、幅は x、高さは y、奥行きは z の向きである。表面だけを持ち、軸ごとの分割数(1以上64以下の箱の分割数)でマス目に分ける。頂点は面どうしで共有し、面は外向き(表から見て角が反時計回り)である。
//! 参照: `_doc/設計/モデル編集の道具の第1段の実装の設計.md` の判断A3。

#[path = "箱のメッシュ/箱のメッシュの計算.rs"]
mod 箱のメッシュの計算;
#[path = "箱のメッシュ/箱の寸法def.rs"]
mod 箱の寸法def;
#[path = "箱のメッシュ/箱の寸法parameter.rs"]
mod 箱の寸法parameter;
#[path = "箱のメッシュ/箱の寸法の生成error.rs"]
mod 箱の寸法の生成error;
#[path = "箱のメッシュ/箱の寸法の項目def.rs"]
mod 箱の寸法の項目def;
#[path = "箱のメッシュ/箱の項目def.rs"]
mod 箱の項目def;

pub use 箱の寸法def::箱の寸法;
pub use 箱の寸法parameter::箱の寸法Parameter;
pub use 箱の寸法の生成error::箱の寸法の生成Error;
pub use 箱の寸法の項目def::箱の寸法の項目;
pub use 箱の項目def::箱の項目;

/// @explain @contract 箱の分割数とは、箱の1つの軸を等分する数のことである。1以上64以下である。
pub type 箱の分割数 = crate::元の形の分割数<1>;
