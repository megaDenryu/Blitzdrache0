//! 鏡像: 鏡像の層の設定(軸と鏡の面の位置と、継ぎ目をつなぐか・許容の幅・鏡の面を超えないか・残す側)と、入力のメッシュの全部の要素を鏡の面で映して足す計算。
//! 元の要素は残したまま、頂点と面を映して足す。鏡の面の上にある頂点も共有せず、個別に映して足す。継ぎ目をつなぐことと、鏡の面を超えないこと(反対側を切り落とすこと)は、設定が持ち、計算が読む。
//! 参照: `_doc/設計/モデル編集の道具の第1段の実装の設計.md` の判断A5。

#[path = "鏡像/前の鏡の像def.rs"]
mod 前の鏡の像def;
#[path = "鏡像/残す側def.rs"]
mod 残す側def;
#[path = "鏡像/鏡像の側の当て先を元の側へ移す計算.rs"]
mod 鏡像の側の当て先を元の側へ移す計算;
#[path = "鏡像/鏡の出力の並び順.rs"]
mod 鏡の出力の並び順;

#[path = "鏡像/鏡像の計算.rs"]
mod 鏡像の計算;
#[path = "鏡像/鏡像の設定def.rs"]
mod 鏡像の設定def;
#[path = "鏡像/鏡像の設定parameterdef.rs"]
mod 鏡像の設定parameterdef;
#[path = "鏡像/鏡像の設定の生成errordef.rs"]
mod 鏡像の設定の生成errordef;

pub(crate) use 前の鏡の像def::前の鏡の像;
pub use 残す側def::残す側;
pub use 鏡像の設定def::鏡像の設定;
pub use 鏡像の設定parameterdef::鏡像の設定Parameter;
pub use 鏡像の設定の生成errordef::鏡像の設定の生成Error;
