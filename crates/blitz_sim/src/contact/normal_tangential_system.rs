//! 接触点集合1つの法線と接線を同じ対称行列へ入れて1回で解く連立方程式(判断12・判断13)。粘着の候補はこの連立方程式の解である。
//! 法線の行は非貫通(判断12)がその反復に解くべき右辺 −C_n − α̃ λ_n を持ち、接線の行は錨の接線変位を零へ戻す
//! 右辺 −C_t を持つ(C_t が解けたと見なす許容差の内側の点の行は積まない。判断13の2026-09-12の改訂)。求まるのは、貫通の解消と接線の補正と、接線の力が作る回転を打ち消す法線の荷重の
//! 移し替えの3つが同時に釣り合った1つの解である。
//! 法線を先に確定してから右辺が零の混合連立方程式を足す2段の形にすると、前段の非貫通が作った接線変位を後段がもう一度
//! 払うことになる。前段の有限回転を後段の線形化が完全には取り消せず、錨の接線変位が反復のたびに作り直されて
//! 接線の乗数が積み増され、傾きの正接が静止摩擦係数より小さい坂でも円錐を超える。
//! 有効集合は、有効な点の数が多い階層から順に部分集合を走査し、相補条件を満たす候補が見つかった階層で打ち切って
//! 選ぶ(`部分集合の探索`)。決着の第1の鍵が点の数であるため、結果は全走査と1ビットも変わらない。全走査は試験専用の
//! 正典(`全走査の正典`)として残し、一致を反証が固定する。枢軸を順に動かす形は、外す条件と入れ直す条件が
//! 同じ点について同時に成り立つ材料が坂の場面に実在するため終了しない。
//! 行が2つの参加者への符号付きの勾配を持つのは、法線と接線の交差の項の符号が参加者ごとの勾配で決まるためである。
//! この連立方程式と同じ式を倍精度で持つ試験専用の参照計算を`倍精度の参照計算`が持つ(Issue #59の数値契約の診断)。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断13: 静止摩擦は錨からの接線変位を零へ戻す位置拘束であり、クーロン円錐の内側でだけ効く」

#[path = "normal_tangential_system/acceptance.rs"]
mod acceptance;
#[path = "normal_tangential_system/candidate.rs"]
mod candidate;
#[path = "normal_tangential_system/complementarity.rs"]
mod complementarity;
#[cfg(test)]
#[path = "normal_tangential_system/random_system_fixture.rs"]
mod random_system_fixture;
#[path = "normal_tangential_system/reduced_system.rs"]
mod reduced_system;
#[path = "normal_tangential_system/reduced_system_point_mapping.rs"]
mod reduced_system_point_mapping;
#[path = "normal_tangential_system/reduced_system_pseudo_inverse_inputs.rs"]
mod reduced_system_pseudo_inverse_inputs;
#[path = "normal_tangential_system/reduced_system_residual.rs"]
mod reduced_system_residual;
#[cfg(test)]
#[path = "normal_tangential_system/reduced_system_tolerance_scale.rs"]
mod reduced_system_tolerance_scale;
#[path = "normal_tangential_system/solution.rs"]
mod solution;
#[path = "normal_tangential_system/system.rs"]
mod system;
#[cfg(test)]
#[path = "normal_tangential_system/system_fixture.rs"]
mod system_fixture;
#[cfg(test)]
#[path = "normal_tangential_system/tolerance_scale.rs"]
mod tolerance_scale;
#[cfg(test)]
#[path = "normal_tangential_system/一点だけの接触tests.rs"]
mod 一点だけの接触tests;
#[cfg(test)]
#[path = "normal_tangential_system/一点だけの接触test準備.rs"]
mod 一点だけの接触test準備;
#[cfg(test)]
#[path = "normal_tangential_system/倍精度の参照計算.rs"]
mod 倍精度の参照計算;
#[cfg(test)]
#[path = "normal_tangential_system/偽の固有値の下限に対する固有の向きの分布def.rs"]
mod 偽の固有値の下限に対する固有の向きの分布def;
#[path = "normal_tangential_system/全走査の正典.rs"]
mod 全走査の正典;
#[cfg(test)]
#[path = "normal_tangential_system/剛体の一般化自由度へ入る補正の大きさdef.rs"]
mod 剛体の一般化自由度へ入る補正の大きさdef;
#[cfg(test)]
#[path = "normal_tangential_system/単精度の解の内訳def.rs"]
mod 単精度の解の内訳def;
#[path = "normal_tangential_system/参加者への補正.rs"]
mod 参加者への補正;
#[cfg(test)]
#[path = "normal_tangential_system/受理の倍率の届く先def.rs"]
mod 受理の倍率の届く先def;
#[cfg(test)]
#[path = "normal_tangential_system/固有値を最大で割った相対値の広がりdef.rs"]
mod 固有値を最大で割った相対値の広がりdef;
#[cfg(test)]
#[path = "normal_tangential_system/増分と不確かさの率の広がりdef.rs"]
mod 増分と不確かさの率の広がりdef;
#[cfg(test)]
#[path = "normal_tangential_system/平行移動tests.rs"]
mod 平行移動tests;
#[path = "normal_tangential_system/抜き出した行の並びdef.rs"]
mod 抜き出した行の並びdef;
#[cfg(test)]
#[path = "normal_tangential_system/擬似乱数test準備.rs"]
mod 擬似乱数test準備;
#[cfg(test)]
#[path = "normal_tangential_system/桁ごとの度数def.rs"]
mod 桁ごとの度数def;
#[path = "normal_tangential_system/法線と接線の連立方程式の有効集合def.rs"]
mod 法線と接線の連立方程式の有効集合def;
#[path = "normal_tangential_system/相補条件を満たす有効集合を探した結末def.rs"]
mod 相補条件を満たす有効集合を探した結末def;
#[path = "normal_tangential_system/解いた行の残差と補正の大きさdef.rs"]
mod 解いた行の残差と補正の大きさdef;
#[cfg(test)]
#[path = "normal_tangential_system/許容差tests.rs"]
mod 許容差tests;
#[cfg(test)]
#[path = "normal_tangential_system/許容差の候補.rs"]
mod 許容差の候補;
#[cfg(test)]
#[path = "normal_tangential_system/許容差の適用.rs"]
mod 許容差の適用;
#[path = "normal_tangential_system/部分集合の探索.rs"]
mod 部分集合の探索;
#[cfg(test)]
#[path = "normal_tangential_system/部分集合の探索の一致tests.rs"]
mod 部分集合の探索の一致tests;
#[path = "normal_tangential_system/部分集合を解いた回数def.rs"]
mod 部分集合を解いた回数def;
#[path = "normal_tangential_system/錨の接線変位を零へ戻す一行def.rs"]
mod 錨の接線変位を零へ戻す一行def;
#[cfg(test)]
#[path = "normal_tangential_system/順序tests.rs"]
mod 順序tests;

#[cfg(test)]
pub(in crate::contact) use acceptance::受理の契約を破った理由;
pub use acceptance::混合連立方程式の受理の結果;
pub use system::接触点集合の法線と接線の連立方程式;
#[cfg(test)]
pub(in crate::contact) use tolerance_scale::解けたと見なす許容差の倍率;
#[cfg(test)]
pub(in crate::contact) use 倍精度の参照計算::{倍精度のメートル, 倍精度の円錐の判定, 倍精度の参照の結末, 倍精度の解の内訳, 倍精度の連立方程式の固有値, 参照計算の許容差の由来};
#[cfg(test)]
pub(in crate::contact) use 偽の固有値の下限に対する固有の向きの分布def::偽の固有値の下限に対する固有の向きの分布;
#[cfg(test)]
pub(in crate::contact) use 単精度の解の内訳def::{単精度の固有の向きの内訳, 単精度の解の内訳, 連立方程式の固有値};
#[cfg(test)]
pub(in crate::contact) use 受理の倍率の届く先def::{受理の倍率の届く先, 行を積む閾値の倍率};
#[cfg(test)]
pub(in crate::contact) use 固有値を最大で割った相対値の広がりdef::固有値を最大で割った相対値の広がり;
#[cfg(test)]
pub(in crate::contact) use 増分と不確かさの率の広がりdef::増分と不確かさの率の広がり;
#[cfg(test)]
pub(in crate::contact) use 桁ごとの度数def::桁ごとの度数;
#[cfg(test)]
pub(in crate::contact) use 許容差の候補::{偽の固有値の下限を導く取り決め, 擬似逆行列を構成するときに右辺の向きを捨てる判定の適用規則, 解けたと見なす許容差を導く座標の由来};
#[cfg(test)]
pub(in crate::contact) use 許容差の適用::{接線の行への許容差の適用規則, 試験の許容差の適用規則};
pub use 錨の接線変位を零へ戻す一行def::錨の接線変位を零へ戻す一行;

// 解と結末を外へ出す口。本番の細分の工程(判断19)が接触点集合ごとの粘着の候補を解くために読む。
pub use solution::接触点集合の法線と接線の同時解;
pub use 相補条件を満たす有効集合を探した結末def::相補条件を満たす有効集合を探した結末;
pub use 部分集合を解いた回数def::部分集合を解いた回数;
