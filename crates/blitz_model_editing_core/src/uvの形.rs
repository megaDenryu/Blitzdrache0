//! uvの形: 面の角ごとの UV の値。UV の位置(有限の2成分)と、UV の位置を動かす量と、面の角の UV(未設定か、置いた位置か)と、面の角を UV のつながりの島へ分ける計算。
//! UV は、メッシュの表面の各点が、テクスチャの画像のどの位置に当たるかを表す2次元の座標である。メッシュは、面の角の領域の属性(`属性の名前::UV`)として持つ。UV の組は1つだけ持つ。
//! UV の位置は 0 から 1 の外も許し、作るときに丸めず、範囲へ収めない。UV が無い状態は `面の角のUV::未設定` で表し、有効な (0, 0) と区別する。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断3。

#[path = "uvの形/uvのつながりの島.rs"]
mod uvのつながりの島;
#[path = "uvの形/uvの位置def.rs"]
mod uvの位置def;
#[path = "uvの形/uvの位置の生成errordef.rs"]
mod uvの位置の生成errordef;
#[path = "uvの形/uvの移動量def.rs"]
mod uvの移動量def;
#[path = "uvの形/uvの移動量の生成errordef.rs"]
mod uvの移動量の生成errordef;
#[path = "uvの形/面の角のuvdef.rs"]
mod 面の角のuvdef;

pub use uvのつながりの島::calcuvのつながりの島list;
pub use uvの位置def::UVの位置;
pub use uvの位置の生成errordef::UVの位置の生成Error;
pub use uvの移動量def::UVの移動量;
pub use uvの移動量の生成errordef::UVの移動量の生成Error;
pub use 面の角のuvdef::面の角のUV;
