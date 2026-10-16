//! クラスタ多光源のCPU正本。担うのは、点光源が光を届かせる範囲の算術と、画面と奥行きを区切った格子の
//! どのセルへどの光が届くかを決める数学を、GPUから独立に定義することである。Vulkanの資源もシェーダーも
//! ディスクリプタも知らず、同じ入力からは常に同じ出力を返す。
//!
//! blitz_engineでなくこのクレートへ置くのは、格子が画面の画素とビュー空間の奥行きで区切られており、
//! blitz_engineが画面の画素も透視投影も知らないためである。局所可視性補正が同じ理由でこのクレートに在る。
//!
//! 計算を単精度で行うのは、写しがGPUの単精度で同じ式を踏むためである。倍精度で組み立てると、セルの境界に
//! 乗った光で正本と写しの答えが分かれ、その差が写しの誤りと見分けられなくなる。単精度では刻みが粗く境界が
//! 隣のセルへずれる中間(添字と分割数の割り算・指数の刻み)だけを倍精度で作り、狭める場所を1箇所へ閉じる。
//!
//! 内側は3層に分かれる。量(影響半径・打ち切りの閾値・減衰の窓・点光源の放射・推奨の影響半径)、格子の形
//! (分割数・奥行き範囲・視野の半角の正接・平行投影の映す範囲・セル添字)、格子の写像(透視投影と平行投影それぞれのセル添字の決定・2つを映し方の選択肢にまとめた写像・セルの錐台と直方体・球との交差)であり、
//! 依存はこの並びの向きにだけ流れる。
//!
//! 参照: `_doc/設計/クラスタ多光源と点光源の影.md`

#[path = "クラスタ多光源/attenuation_window.rs"]
mod attenuation_window;
#[path = "クラスタ多光源/cell_frustum.rs"]
mod cell_frustum;
#[path = "クラスタ多光源/interval.rs"]
mod interval;
#[path = "クラスタ多光源/narrowing.rs"]
mod narrowing;
#[path = "クラスタ多光源/クラスタの奥行き範囲def.rs"]
mod クラスタの奥行き範囲def;
#[path = "クラスタ多光源/クラスタ写像def.rs"]
mod クラスタ写像def;
#[path = "クラスタ多光源/クラスタ多光源入力error.rs"]
mod クラスタ多光源入力error;
#[path = "クラスタ多光源/クラスタ格子のセルの直方体def.rs"]
mod クラスタ格子のセルの直方体def;
#[path = "クラスタ多光源/クラスタ格子のセルの立体def.rs"]
mod クラスタ格子のセルの立体def;
#[path = "クラスタ多光源/クラスタ格子のセル添字def.rs"]
mod クラスタ格子のセル添字def;
#[path = "クラスタ多光源/クラスタ格子の分割数def.rs"]
mod クラスタ格子の分割数def;
#[path = "クラスタ多光源/クラスタ選別の割り当て統計def.rs"]
mod クラスタ選別の割り当て統計def;
#[path = "クラスタ多光源/セルのタイルの区間def.rs"]
mod セルのタイルの区間def;
#[path = "クラスタ多光源/セルの光の区間def.rs"]
mod セルの光の区間def;
#[path = "クラスタ多光源/セルの光の容量.rs"]
mod セルの光の容量;
#[path = "クラスタ多光源/セルの境界の余白.rs"]
mod セルの境界の余白;
#[path = "クラスタ多光源/セルの対応.rs"]
mod セルの対応;
#[path = "クラスタ多光源/セルの面の四角形.rs"]
mod セルの面の四角形;
#[path = "クラスタ多光源/割り当ての数え.rs"]
mod 割り当ての数え;
#[path = "クラスタ多光源/割り当ての突き合わせ.rs"]
mod 割り当ての突き合わせ;
#[path = "クラスタ多光源/四角形までの距離.rs"]
mod 四角形までの距離;
#[path = "クラスタ多光源/奥行きの薄切り.rs"]
mod 奥行きの薄切り;
#[path = "クラスタ多光源/局所光の影響範囲の球def.rs"]
mod 局所光の影響範囲の球def;
#[path = "クラスタ多光源/平行投影のクラスタの奥行き範囲def.rs"]
mod 平行投影のクラスタの奥行き範囲def;
#[path = "クラスタ多光源/平行投影のクラスタ写像def.rs"]
mod 平行投影のクラスタ写像def;
#[path = "クラスタ多光源/平行投影のセルの対応.rs"]
mod 平行投影のセルの対応;
#[path = "クラスタ多光源/平行投影の奥行きの薄切り.rs"]
mod 平行投影の奥行きの薄切り;
#[path = "クラスタ多光源/平行投影の映す範囲の半分の長さdef.rs"]
mod 平行投影の映す範囲の半分の長さdef;
#[path = "クラスタ多光源/平行投影への対応def.rs"]
mod 平行投影への対応def;
#[path = "クラスタ多光源/影響半径def.rs"]
mod 影響半径def;
#[path = "クラスタ多光源/打ち切りの閾値def.rs"]
mod 打ち切りの閾値def;
#[path = "クラスタ多光源/推奨の影響半径.rs"]
mod 推奨の影響半径;
#[path = "クラスタ多光源/映し方ごとのクラスタ写像def.rs"]
mod 映し方ごとのクラスタ写像def;
#[path = "クラスタ多光源/映し方に依らないクラスタ格子の形def.rs"]
mod 映し方に依らないクラスタ格子の形def;
#[path = "クラスタ多光源/点光源の放射def.rs"]
mod 点光源の放射def;
#[path = "クラスタ多光源/球との交差.rs"]
mod 球との交差;
#[path = "クラスタ多光源/球との厳密な交差.rs"]
mod 球との厳密な交差;
#[path = "クラスタ多光源/画面のタイル.rs"]
mod 画面のタイル;
#[path = "クラスタ多光源/視野の半角の正接def.rs"]
mod 視野の半角の正接def;
#[path = "クラスタ多光源/読み戻した割り当ての確認.rs"]
mod 読み戻した割り当ての確認;

#[cfg(test)]
#[path = "クラスタ多光源/cell_frustum_tests.rs"]
mod cell_frustum_tests;
#[cfg(test)]
#[path = "クラスタ多光源/frustum_sampling.rs"]
mod frustum_sampling;
#[cfg(test)]
#[path = "クラスタ多光源/クラスタ写像tests.rs"]
mod クラスタ写像tests;
#[cfg(test)]
#[path = "クラスタ多光源/クラスタ多光源test準備.rs"]
mod クラスタ多光源test準備;
#[cfg(test)]
#[path = "クラスタ多光源/セル添字tests.rs"]
mod セル添字tests;
#[cfg(test)]
#[path = "クラスタ多光源/単精度の写し.rs"]
mod 単精度の写し;
#[cfg(test)]
#[path = "クラスタ多光源/単精度の写しの一致tests.rs"]
mod 単精度の写しの一致tests;
#[cfg(test)]
#[path = "クラスタ多光源/単精度の写しの標本.rs"]
mod 単精度の写しの標本;
#[cfg(test)]
#[path = "クラスタ多光源/平行投影test準備.rs"]
mod 平行投影test準備;
#[cfg(test)]
#[path = "クラスタ多光源/平行投影のセルの直方体tests.rs"]
mod 平行投影のセルの直方体tests;
#[cfg(test)]
#[path = "クラスタ多光源/平行投影のセル添字tests.rs"]
mod 平行投影のセル添字tests;
#[cfg(test)]
#[path = "クラスタ多光源/平行投影の写像の材料の拒否tests.rs"]
mod 平行投影の写像の材料の拒否tests;
#[cfg(test)]
#[path = "クラスタ多光源/平行投影の割り当ての突き合わせtests.rs"]
mod 平行投影の割り当ての突き合わせtests;
#[cfg(test)]
#[path = "クラスタ多光源/平行投影の単精度の写し.rs"]
mod 平行投影の単精度の写し;
#[cfg(test)]
#[path = "クラスタ多光源/平行投影の単精度の写しの一致tests.rs"]
mod 平行投影の単精度の写しの一致tests;
#[cfg(test)]
#[path = "クラスタ多光源/平行投影の単精度の写しの区間tests.rs"]
mod 平行投影の単精度の写しの区間tests;
#[cfg(test)]
#[path = "クラスタ多光源/平行投影の取りこぼしtests.rs"]
mod 平行投影の取りこぼしtests;
#[cfg(test)]
#[path = "クラスタ多光源/平行投影の独立した構成tests.rs"]
mod 平行投影の独立した構成tests;
#[cfg(test)]
#[path = "クラスタ多光源/推奨の影響半径tests.rs"]
mod 推奨の影響半径tests;
#[cfg(test)]
#[path = "クラスタ多光源/減衰tests.rs"]
mod 減衰tests;
#[cfg(test)]
#[path = "クラスタ多光源/点光源の放射tests.rs"]
mod 点光源の放射tests;
#[cfg(test)]
#[path = "クラスタ多光源/独立した構成.rs"]
mod 独立した構成;
#[cfg(test)]
#[path = "クラスタ多光源/球との交差tests.rs"]
mod 球との交差tests;
#[cfg(test)]
#[path = "クラスタ多光源/球との厳密な交差tests.rs"]
mod 球との厳密な交差tests;
#[cfg(test)]
#[path = "クラスタ多光源/球と錐台の境界tests.rs"]
mod 球と錐台の境界tests;

pub use attenuation_window::減衰の窓;
pub use cell_frustum::クラスタ格子のセルの錐台;
pub use interval::区間;
pub use クラスタの奥行き範囲def::クラスタの奥行き範囲;
pub use クラスタ写像def::クラスタ写像;
pub use クラスタ多光源入力error::クラスタ多光源入力Error;
pub use クラスタ格子のセルの直方体def::クラスタ格子のセルの直方体;
pub use クラスタ格子のセル添字def::クラスタ格子のセル添字;
pub use クラスタ格子の分割数def::クラスタ格子の分割数;
pub use クラスタ選別の割り当て統計def::クラスタ選別の割り当て統計;
pub use セルの光の区間def::セルの光の区間;
pub use セルの光の容量::{クラスタ光添字列の要素数, セル1つが指せる局所光の上限件数};
pub use セルの境界の余白::{セルの奥行きを広げる相対量, セルの横と縦を広げる画素数};
pub use 局所光の影響範囲の球def::局所光の影響範囲の球;
pub use 平行投影のクラスタの奥行き範囲def::平行投影のクラスタの奥行き範囲;
pub use 平行投影のクラスタ写像def::平行投影のクラスタ写像;
pub use 平行投影の映す範囲の半分の長さdef::平行投影の映す範囲の半分の長さ;
pub use 平行投影への対応def::クラスタの選別の計算;
pub use 影響半径def::影響半径;
pub use 打ち切りの閾値def::打ち切りの閾値;
pub use 推奨の影響半径::try_calc強度と打ち切りの閾値から推奨の影響半径;
pub use 映し方ごとのクラスタ写像def::映し方ごとのクラスタ写像;
pub use 点光源の放射def::点光源の放射;
pub use 視野の半角の正接def::視野の半角の正接;
