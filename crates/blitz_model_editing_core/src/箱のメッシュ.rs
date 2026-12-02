//! 箱のメッシュ: 元の形の層の第1段の形である箱の寸法と、その箱の寸法と層の識別子から表面のメッシュを作る計算を持つ。
//! 箱は中心を原点に置き、幅を x、高さを y、奥行きを z の向きに当てる。表面だけを持ち、軸ごとの分割数(1以上64以下の箱の分割数)でマス目に分ける。頂点は面どうしで共有し、面は外向き(表から見て角が反時計回り)である。
//! 参照: `_doc/設計/モデル編集の道具の第1段の実装の設計.md` の判断A3。

#[path = "箱のメッシュ/箱のメッシュの計算.rs"]
mod 箱のメッシュの計算;
#[path = "箱のメッシュ/箱の分割数def.rs"]
mod 箱の分割数def;
#[path = "箱のメッシュ/箱の分割数の生成errordef.rs"]
mod 箱の分割数の生成errordef;
#[path = "箱のメッシュ/箱の寸法def.rs"]
mod 箱の寸法def;
#[path = "箱のメッシュ/箱の寸法parameterdef.rs"]
mod 箱の寸法parameterdef;
#[path = "箱のメッシュ/箱の寸法の生成errordef.rs"]
mod 箱の寸法の生成errordef;
#[path = "箱のメッシュ/箱の寸法の項目def.rs"]
mod 箱の寸法の項目def;

pub use 箱の分割数def::箱の分割数;
pub use 箱の分割数の生成errordef::箱の分割数の生成Error;
pub use 箱の寸法def::箱の寸法;
pub use 箱の寸法parameterdef::箱の寸法Parameter;
pub use 箱の寸法の生成errordef::箱の寸法の生成Error;
pub use 箱の寸法の項目def::箱の寸法の項目;
