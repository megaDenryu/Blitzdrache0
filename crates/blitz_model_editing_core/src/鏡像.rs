//! 鏡像: 鏡像の層の設定(軸と鏡の面の位置と、継ぎ目をつなぐか・許容の幅・鏡の面を超えないか・残す側)と、入力のメッシュの全部の要素を鏡の面で映して足す計算。
//! 鏡の面で形を切り、継ぎ目の頂点を共有するかを設定で決める。鏡像の層より下の層で頂点を動かす変位を、鏡の面に留めて止める縛り(`鏡の面での縛りList`)もここに置く。
//! 手動編集の層が並べ替えで鏡像の層の下へ動くとき、鏡の像の識別子と位置と変位を元の側へ移す書き換え(`当て先の書き換え`)と、継ぎ目の頂点の表もここに置く。
//! 参照: `_doc/設計/モデル編集の道具の第1段の実装の設計.md` の判断A5。

#[path = "鏡像/またいだ鏡像の層def.rs"]
mod またいだ鏡像の層def;
#[path = "鏡像/像の側の失われる値の数def.rs"]
mod 像の側の失われる値の数def;
#[path = "鏡像/前の鏡の像def.rs"]
mod 前の鏡の像def;
#[path = "鏡像/控えた面を元の側へ畳む計算.rs"]
mod 控えた面を元の側へ畳む計算;
#[path = "鏡像/残す側def.rs"]
mod 残す側def;
#[path = "鏡像/鏡に映した変位の計算.rs"]
mod 鏡に映した変位の計算;
#[path = "鏡像/鏡の出力の並び順.rs"]
mod 鏡の出力の並び順;
#[path = "鏡像/鏡像の下へ畳んだ値def.rs"]
mod 鏡像の下へ畳んだ値def;
#[path = "鏡像/鏡像の側の当て先を元の側へ移す計算.rs"]
mod 鏡像の側の当て先を元の側へ移す計算;

#[path = "鏡像/鏡像の計算.rs"]
mod 鏡像の計算;
#[path = "鏡像/鏡像の設定def.rs"]
mod 鏡像の設定def;
#[path = "鏡像/鏡像の設定parameterdef.rs"]
mod 鏡像の設定parameterdef;
#[path = "鏡像/鏡像の設定の生成errordef.rs"]
mod 鏡像の設定の生成errordef;

#[path = "鏡像/像の側の要素の行き先def.rs"]
mod 像の側の要素の行き先def;
#[path = "鏡像/像の側の要素の行き先を調べる計算.rs"]
mod 像の側の要素の行き先を調べる計算;
#[path = "鏡像/像を剥がした要素def.rs"]
mod 像を剥がした要素def;
#[path = "鏡像/入力頂点の分類def.rs"]
mod 入力頂点の分類def;
#[path = "鏡像/切った後の頂点番号def.rs"]
mod 切った後の頂点番号def;
#[path = "鏡像/切った頂点の由来def.rs"]
mod 切った頂点の由来def;
#[path = "鏡像/切り口に沿う輪の計算.rs"]
mod 切り口に沿う輪の計算;
#[path = "鏡像/前に適用した鏡像def.rs"]
pub(crate) mod 前に適用した鏡像def;
#[path = "鏡像/変位を鏡の面で縛る計算.rs"]
mod 変位を鏡の面で縛る計算;
#[path = "鏡像/当て先の書き換えdef.rs"]
mod 当て先の書き換えdef;
#[path = "鏡像/残る外周def.rs"]
mod 残る外周def;
#[path = "鏡像/由来と鏡の像の対応def.rs"]
mod 由来と鏡の像の対応def;
#[path = "鏡像/継ぎ目の頂点の表def.rs"]
mod 継ぎ目の頂点の表def;
#[path = "鏡像/継ぎ目を持つ鏡像の計算.rs"]
mod 継ぎ目を持つ鏡像の計算;
#[path = "鏡像/鏡の面からの距離def.rs"]
mod 鏡の面からの距離def;
#[path = "鏡像/鏡の面での縛りdef.rs"]
mod 鏡の面での縛りdef;
#[path = "鏡像/鏡の面での縛りlistdef.rs"]
mod 鏡の面での縛りlistdef;
#[path = "鏡像/鏡の面での縛り方def.rs"]
mod 鏡の面での縛り方def;
#[path = "鏡像/鏡の面で切った面の計算.rs"]
mod 鏡の面で切った面の計算;
#[path = "鏡像/鏡の面で切った頂点def.rs"]
mod 鏡の面で切った頂点def;
#[path = "鏡像/鏡の面で切った頂点と切り口def.rs"]
mod 鏡の面で切った頂点と切り口def;
#[path = "鏡像/鏡の面に対する頂点の側def.rs"]
mod 鏡の面に対する頂点の側def;
#[path = "鏡像/頂点の側が同じ鏡像の計算.rs"]
mod 頂点の側が同じ鏡像の計算;

pub(crate) use またいだ鏡像の層def::またいだ鏡像の層;
pub use 像の側の失われる値の数def::像の側の失われる値の数;
pub(crate) use 像の側の要素の行き先def::像の側の要素の行き先;
pub(crate) use 像を剥がした要素def::像を剥がした要素;
pub(crate) use 前の鏡の像def::前の鏡の像;
pub(crate) use 当て先の書き換えdef::当て先の書き換え;
pub use 残す側def::残す側;
pub(crate) use 継ぎ目の頂点の表def::継ぎ目の頂点の表;
pub(crate) use 鏡の面からの距離def::鏡の面からの距離;
pub(crate) use 鏡の面での縛りdef::鏡の面での縛り;
pub(crate) use 鏡の面での縛りlistdef::鏡の面での縛りList;
pub(crate) use 鏡の面での縛り方def::鏡の面での縛り方;
pub(crate) use 鏡像の下へ畳んだ値def::鏡像の下へ畳んだ値;
pub use 鏡像の設定def::鏡像の設定;
pub use 鏡像の設定parameterdef::鏡像の設定Parameter;
pub use 鏡像の設定の生成errordef::鏡像の設定の生成Error;
