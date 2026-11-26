//! 識別子および面の最近点を使って、控えた値を今のメッシュへ写し直すクレート内部の計算。

#[path = "位置による写し直し/三角形の箱の木def.rs"]
mod 三角形の箱の木def;
#[path = "位置による写し直し/三角形の索引def.rs"]
mod 三角形の索引def;
#[path = "位置による写し直し/三角形の辺kinddef.rs"]
mod 三角形の辺kinddef;
#[path = "位置による写し直し/三角形の重心座標def.rs"]
mod 三角形の重心座標def;
#[path = "位置による写し直し/今の頂点の位置mapdef.rs"]
mod 今の頂点の位置mapdef;
#[path = "位置による写し直し/値を写し直す控えdef.rs"]
mod 値を写し直す控えdef;
#[path = "位置による写し直し/値を持つ三角形listdef.rs"]
mod 値を持つ三角形listdef;
#[path = "位置による写し直し/写し直しの三角形def.rs"]
mod 写し直しの三角形def;
#[path = "位置による写し直し/写し直しの元の面def.rs"]
mod 写し直しの元の面def;
#[path = "位置による写し直し/座標軸に沿った箱def.rs"]
mod 座標軸に沿った箱def;
#[path = "位置による写し直し/控えた値の頂点def.rs"]
mod 控えた値の頂点def;
#[path = "位置による写し直し/最近点の候補def.rs"]
mod 最近点の候補def;
#[path = "位置による写し直し/最近点の距離と重心座標def.rs"]
mod 最近点の距離と重心座標def;
#[path = "位置による写し直し/箱の分割軸kinddef.rs"]
mod 箱の分割軸kinddef;
#[path = "位置による写し直し/範囲の外の扱いdef.rs"]
mod 範囲の外の扱いdef;
#[path = "位置による写し直し/距離の2乗def.rs"]
mod 距離の2乗def;
#[path = "位置による写し直し/面の上で混ぜる値def.rs"]
mod 面の上で混ぜる値def;
#[path = "位置による写し直し/面の値補間def.rs"]
mod 面の値補間def;
#[path = "位置による写し直し/面の角の値補間def.rs"]
mod 面の角の値補間def;

#[path = "位置による写し直し/変位の対応def.rs"]
mod 変位の対応def;
#[path = "位置による写し直し/変位の対応listdef.rs"]
mod 変位の対応listdef;
pub(crate) use 値を写し直す控えdef::値を写し直す控え;
pub(crate) use 変位の対応listdef::変位の対応List;
pub(crate) use 控えた値の頂点def::控えた値の頂点;
pub(crate) use 範囲の外の扱いdef::範囲の外の扱い;
pub(crate) use 面の上で混ぜる値def::面の上で混ぜる値;
pub(crate) use 面の角の値補間def::{動いた元の面を差し替えた索引, 面の角の値補間, 面の角の値補間の組み立て器};
