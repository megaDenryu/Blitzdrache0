//! @explain @contract @external @see 描く操作の列。Canvas の描き方(経路・塗る・線を引く・変換の積み重ね・不透明度・切り抜き・線の端と継ぎ目)を写して、これから描く操作を積む型と、積んだ操作を読む型を持つ。
//!
//! 意味は Canvas に合わせる。変換は2行3列の行列で持ち、経路の点はその点を足した時点の行列で写して持つ。塗る操作と線を引く操作はその時点の行列を一緒に持ち、グラデーションの座標と線の太さはその行列で解釈する。
//! 塗りの規則は nonzero、継ぎ目の既定はマイター(限界10)、端の既定は平ら(butt)である。弧と楕円の弧は、足した時点の行列と元の値のまま持つ。切り抜きは凸の形に限る。
//! 参照: `_doc/設計/ミュシャ風の装飾/任務Aの設計.md` の判断2と判断8。

#[path = "描く操作の列/作りかけの経路def.rs"]
mod 作りかけの経路def;
#[path = "描く操作の列/凸の切り抜きdef.rs"]
mod 凸の切り抜きdef;
#[path = "描く操作の列/塗る操作def.rs"]
mod 塗る操作def;
#[path = "描く操作の列/変換の行列def.rs"]
mod 変換の行列def;
#[path = "描く操作の列/拡大の倍率def.rs"]
mod 拡大の倍率def;
#[path = "描く操作の列/描く操作def.rs"]
mod 描く操作def;
#[path = "描く操作の列/描く操作の列def.rs"]
mod 描く操作の列def;
#[path = "描く操作の列/描く状態def.rs"]
mod 描く状態def;
#[path = "描く操作の列/楕円の弧def.rs"]
mod 楕円の弧def;
#[path = "描く操作の列/経路def.rs"]
mod 経路def;
#[path = "描く操作の列/経路の切り抜きerror.rs"]
mod 経路の切り抜きerror;
#[path = "描く操作の列/経路の区間def.rs"]
mod 経路の区間def;
#[path = "描く操作の列/線の形def.rs"]
mod 線の形def;
#[path = "描く操作の列/線の端def.rs"]
mod 線の端def;
#[path = "描く操作の列/線の継ぎ目def.rs"]
mod 線の継ぎ目def;
#[path = "描く操作の列/線を引く操作def.rs"]
mod 線を引く操作def;
#[path = "描く操作の列/部分経路def.rs"]
mod 部分経路def;

use 作りかけの経路def::作りかけの経路;
use 描く状態def::描く状態;

pub use 凸の切り抜きdef::凸の切り抜き;
pub use 塗る操作def::塗る操作;
pub use 変換の行列def::変換の行列;
pub use 拡大の倍率def::拡大の倍率;
pub use 描く操作def::描く操作;
pub use 描く操作の列def::描く操作の列;
pub use 楕円の弧def::楕円の弧;
pub use 経路def::経路;
pub use 経路の切り抜きerror::経路の切り抜きError;
pub use 経路の区間def::経路の区間;
pub use 線の形def::線の形;
pub use 線の端def::線の端;
pub use 線の継ぎ目def::線の継ぎ目;
pub use 線を引く操作def::線を引く操作;
pub use 部分経路def::部分経路;
