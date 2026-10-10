//! エンジンのglTF入力契約への適合検査。対象は.glbまたは.gltfの1ファイルであり、返すのは概要と全件の指摘である。1件目で止めない。
//!
//! ローダーの隣に置くのは、契約の正本がローダーの実装だからである。検査は`document::try_文書を開く`・`mesh::try_メッシュデータを取り出す`・
//! `material::try_マテリアルを取り出す`・`archetype_material::try_全段が同じ描画条件かを検査する`をそのまま呼び、読み方と規則の写しを持たない。
//! ローダーを変えた者がこの検査も同じ視野で直せるよう物理的に隣接させる。
//!
//! 検査する契約は3つある。`try_ソースシーンを読み込む`の契約(1ファイル1メッシュ、そのメッシュは複数の材質スロットを持てる)と、
//! `try_原型ソースを読み込む`の契約(複数のメッシュを詳細段の列として読み、全段が1つのマテリアルを共有する)と、
//! `try_部品の原型ソースを読み込む`の契約(段の列として読み、段ごとに複数の材質スロットを許し、接合点を段0のノードから読む)である。
//! どれで検査するかは呼び出し側が`検査する契約`で渡し、文書の形から推し量らない。
//!
//! 入口は`検査の対象のファイル`の役割つきパスであり、集まった指摘と概要は`inspection`の型が所有する。走査の工程はその型のメソッドとして
//! 工程ごとのファイルにある。
//! 参照: `_doc/設計/Blenderアセット運用.md`

#[path = "contract/archetype_detail_order_scan.rs"]
mod archetype_detail_order_scan;
#[path = "contract/archetype_ground_origin_scan.rs"]
mod archetype_ground_origin_scan;
#[path = "contract/archetype_material_agreement.rs"]
mod archetype_material_agreement;
#[path = "contract/archetype_node_scan.rs"]
mod archetype_node_scan;
#[path = "contract/archetype_primitive_scan.rs"]
mod archetype_primitive_scan;
#[path = "contract/archetype_scan.rs"]
mod archetype_scan;
#[path = "contract/finding.rs"]
mod finding;
#[path = "contract/inspection.rs"]
mod inspection;
#[path = "contract/result.rs"]
mod result;
#[path = "contract/target.rs"]
mod target;
#[path = "contract/スキンの走査.rs"]
mod スキンの走査;
#[path = "contract/テクスチャの走査.rs"]
mod テクスチャの走査;
#[path = "contract/ノードの親子関係の索引def.rs"]
mod ノードの親子関係の索引def;
#[path = "contract/ノードの走査.rs"]
mod ノードの走査;
#[path = "contract/プリミティブの保存.rs"]
mod プリミティブの保存;
#[path = "contract/プリミティブの走査.rs"]
mod プリミティブの走査;
#[path = "contract/ベースカラーの走査.rs"]
mod ベースカラーの走査;
#[path = "contract/メッシュデータの確認.rs"]
mod メッシュデータの確認;
#[path = "contract/幾何の走査.rs"]
mod 幾何の走査;
#[path = "contract/接合点の宣言の走査.rs"]
mod 接合点の宣言の走査;
#[path = "contract/接合点の配置の走査.rs"]
mod 接合点の配置の走査;
#[path = "contract/文書の走査.rs"]
mod 文書の走査;
#[path = "contract/材質の宣言の走査.rs"]
mod 材質の宣言の走査;
#[path = "contract/材質の走査.rs"]
mod 材質の走査;
#[path = "contract/材質スロットの参照def.rs"]
mod 材質スロットの参照def;
#[path = "contract/検査する契約def.rs"]
mod 検査する契約def;
#[path = "contract/検査の対象のファイル.rs"]
mod 検査の対象のファイル;
#[path = "contract/検査結果の報告文.rs"]
mod 検査結果の報告文;
#[path = "contract/読まれない材質の宣言の走査.rs"]
mod 読まれない材質の宣言の走査;
#[path = "contract/部品の走査.rs"]
mod 部品の走査;

#[cfg(test)]
#[path = "contract/archetype_fixture.rs"]
mod archetype_fixture;
#[cfg(test)]
#[path = "contract/バイナリ文書test準備.rs"]
mod バイナリ文書test準備;
#[cfg(test)]
#[path = "contract/契約tests.rs"]
mod 契約tests;
#[cfg(test)]
#[path = "contract/文書test準備.rs"]
mod 文書test準備;
#[cfg(test)]
#[path = "contract/部品の詳細段test準備.rs"]
mod 部品の詳細段test準備;

pub use finding::{契約指摘, 重大度};
pub use result::{契約検査概要, 契約検査結果};
pub use 検査する契約def::検査する契約;
pub use 検査の対象のファイル::入力契約を検査するglTFのファイル;
