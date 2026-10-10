//! 形の表現: 物理の問い合わせが相手にする形そのものと、その形を粗く包む境界と、形が住む局所座標系の位置と変位を持つ。
//!
//! ここに在るのは形だけであり、その形がどの物体に属するか・どのチャンクで読み込まれたか・いつ消えるかは
//! 世界側の関心である。形の表現を衝突数学層が一意に所有するのは、同じ形へ複数の層が別々の表現を持つと、
//! 判定に使う形と焼き込みや描画に渡す形がいつか離れるためである。
//!
//! 位置と変位を形と同じところへ置くのは、形の中心と問い合わせの点が同じ1つの局所座標系に住むためである。
//! 別のところへ置くと、形の側と問い合わせの側で座標系の定義が2つに割れる。
//!
//! 実装順7の時点で持つのは、任意姿勢の直方体と、それを包む軸平行の直方体と、直方体を倍精度で読み直した幾何と、
//! 3つの頂点で表す三角形と、形の内側の空間索引が使う倍精度の軸平行の直方体である。判断5が挙げた残りの形状
//! (球・円柱・凸多面体)は実装順8以降でここへ足す。
//!
//! 問い合わせの入力になる形(形を貫く線分・カプセル・形を掃引するカプセル)もここに在る。これらは相手の形の
//! 種類に依らず同じ局所座標系の同じ不変条件を持つため、三角形用と直方体用に写した2つの型を1つへ畳んだもので
//! ある。高さ場への入力は格子原点を基準にした別の座標系に住むため、この統合の対象ではない。
//! 参照: `_doc/設計/世界の形と衝突基盤.md`「層の定義」「判断5: 形状の目録を先に確定する(物理形状と描画形状は別物)」

mod box_face_side;
mod capsule;
mod error;
mod triangle;
#[path = "shape/カプセルの半径の下限.rs"]
mod カプセルの半径の下限;
#[cfg(test)]
#[path = "shape/カプセルの半径の下限tests.rs"]
mod カプセルの半径の下限tests;
#[path = "shape/カプセルの生成errordef.rs"]
mod カプセルの生成errordef;
#[cfg(test)]
#[path = "shape/三角形tests.rs"]
mod 三角形tests;
#[path = "shape/三角形の内側.rs"]
mod 三角形の内側;
#[path = "shape/三角形の面の向きdef.rs"]
mod 三角形の面の向きdef;
#[path = "shape/三角形の頂点の番号def.rs"]
mod 三角形の頂点の番号def;
#[path = "shape/任意姿勢の直方体def.rs"]
mod 任意姿勢の直方体def;
#[path = "shape/任意姿勢の直方体の倍精度の幾何def.rs"]
mod 任意姿勢の直方体の倍精度の幾何def;
#[path = "shape/任意姿勢の直方体の外接する箱.rs"]
mod 任意姿勢の直方体の外接する箱;
#[cfg(test)]
#[path = "shape/任意姿勢の直方体の外接する箱tests.rs"]
mod 任意姿勢の直方体の外接する箱tests;
#[cfg(test)]
#[path = "shape/任意姿勢の直方体の外接する箱test準備.rs"]
mod 任意姿勢の直方体の外接する箱test準備;
#[cfg(test)]
#[path = "shape/任意姿勢の直方体の外接する箱の余白tests.rs"]
mod 任意姿勢の直方体の外接する箱の余白tests;
#[path = "shape/動く任意姿勢の直方体def.rs"]
mod 動く任意姿勢の直方体def;
#[cfg(test)]
#[path = "shape/半分の長さtests.rs"]
mod 半分の長さtests;
#[path = "shape/外向きに丸めて狭める.rs"]
mod 外向きに丸めて狭める;
#[cfg(test)]
#[path = "shape/外向きに丸めて狭めるtests.rs"]
mod 外向きに丸めて狭めるtests;
#[cfg(test)]
#[path = "shape/大域の箱の丸めの余白tests.rs"]
mod 大域の箱の丸めの余白tests;
#[path = "shape/大域の箱の成分.rs"]
mod 大域の箱の成分;
#[path = "shape/大域の箱の覆い.rs"]
mod 大域の箱の覆い;
#[path = "shape/大域の軸平行の直方体def.rs"]
mod 大域の軸平行の直方体def;
#[path = "shape/局所の変位の方向.rs"]
mod 局所の変位の方向;
#[path = "shape/局所の変位の求解.rs"]
mod 局所の変位の求解;
#[path = "shape/局所の箱の覆い.rs"]
mod 局所の箱の覆い;
#[path = "shape/局所座標の軸平行の直方体def.rs"]
mod 局所座標の軸平行の直方体def;
#[cfg(test)]
#[path = "shape/局所座標の軸平行の直方体tests.rs"]
mod 局所座標の軸平行の直方体tests;
#[path = "shape/座標の上限.rs"]
mod 座標の上限;
#[cfg(test)]
#[path = "shape/形test準備.rs"]
mod 形test準備;
#[path = "shape/形の局所座標の位置def.rs"]
mod 形の局所座標の位置def;
#[path = "shape/形の局所座標の変位def.rs"]
mod 形の局所座標の変位def;
#[path = "shape/形の局所座標の生成errordef.rs"]
mod 形の局所座標の生成errordef;
#[path = "shape/形の局所座標の軸def.rs"]
mod 形の局所座標の軸def;
#[path = "shape/形を掃引するカプセルdef.rs"]
mod 形を掃引するカプセルdef;
#[path = "shape/形を貫く線分def.rs"]
mod 形を貫く線分def;
#[path = "shape/直方体の軸ごとの半分の長さdef.rs"]
mod 直方体の軸ごとの半分の長さdef;
#[path = "shape/直方体自身の座標軸def.rs"]
mod 直方体自身の座標軸def;
#[path = "shape/覆いの丸めの余白.rs"]
mod 覆いの丸めの余白;
#[path = "shape/軸平行の直方体def.rs"]
mod 軸平行の直方体def;
#[cfg(test)]
#[path = "shape/軸平行の直方体tests.rs"]
mod 軸平行の直方体tests;
#[path = "shape/面の向きを備えた三角形def.rs"]
mod 面の向きを備えた三角形def;

pub use box_face_side::直方体の面の向き;
pub use capsule::カプセル;
pub use error::直方体の生成Error;
pub use triangle::局所座標の三角形;
pub use カプセルの半径の下限::カプセルの半径の下限メートル;
pub use カプセルの生成errordef::カプセルの生成Error;
pub use 三角形の面の向きdef::三角形の面の向き;
pub use 三角形の頂点の番号def::三角形の頂点の番号;
pub use 任意姿勢の直方体def::任意姿勢の直方体;
pub use 任意姿勢の直方体の倍精度の幾何def::任意姿勢の直方体の倍精度の幾何;
pub use 動く任意姿勢の直方体def::動く任意姿勢の直方体;
pub use 大域の軸平行の直方体def::大域の軸平行の直方体;
pub use 局所座標の軸平行の直方体def::局所座標の軸平行の直方体;
pub use 座標の上限::形状の座標の絶対値の上限メートル;
pub use 形の局所座標の位置def::形の局所座標の位置;
pub use 形の局所座標の変位def::形の局所座標の変位;
pub use 形の局所座標の生成errordef::形の局所座標の生成Error;
pub use 形を掃引するカプセルdef::形を掃引するカプセル;
pub use 形を貫く線分def::形を貫く線分;
pub use 直方体の軸ごとの半分の長さdef::直方体の軸ごとの半分の長さ;
pub use 直方体自身の座標軸def::直方体自身の座標軸;
pub use 軸平行の直方体def::軸平行の直方体;
pub use 面の向きを備えた三角形def::面の向きを備えた三角形;

pub(crate) use 形の局所座標の軸def::形の局所座標の軸;
