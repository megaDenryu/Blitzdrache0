//! 時間再構成: 過去のフレームの結果を今のフレームへ混ぜ合わせる方式の純関数の層。
//! 動きベクトルの規約・履歴の混合・棄却・画素内ずらしの列と語彙の数が多いため、クレートの平坦な再エクスポートへ
//! 混ぜずモジュールごと公開する。
//!
//! この層はGPUもフレームも実時間も知らず、同じ入力からは常に同じ出力を返す。自動露出と局所可視性補正で
//! 確立した様式をそのまま使う。フレームの経路への配線・資源・シェーダーはこの層の外にあり、ここで決めた
//! 規約と関数を段3a以降が使う。
//! 参照: `_doc/設計/時間再構成.md`「判断f: 純関数層の中身」
//!
//! 部品の純関数を1画素ぶんの結果へ束ねる合成の順は`画素ごとの再構成.rs`が1本で持つ。段3bのslangの写しも
//! 検収のハーネスも、部品を自分の順で並べ直さずこの順に従う。
//!
//! この層が最初に固定するのは動きベクトルの規約である。向き・単位・画素内ずらしの差分の含否の3つは、
//! 書く側と読む側の全てへ波及するため、他のどの実装よりも先に型で決める(`motion_vector.rs`が根拠を持つ)。
//!
//! 段3bで入るslangの写しと同じ値でなければならない定数は`constants.rs`が1箇所で持つ。
//! `cargo xtask conform`の定数一致検査への登録は、写しが現れる段3bで行う。

#[path = "時間再構成/constants.rs"]
mod constants;
#[path = "時間再構成/error.rs"]
mod error;
#[path = "時間再構成/method.rs"]
mod method;
#[path = "時間再構成/ずらしの列の添字def.rs"]
mod ずらしの列の添字def;
#[path = "時間再構成/ビュー空間の奥行きdef.rs"]
mod ビュー空間の奥行きdef;
#[path = "時間再構成/今のフレームの寄与率def.rs"]
mod 今のフレームの寄与率def;
#[path = "時間再構成/出現領域の相対許容def.rs"]
mod 出現領域の相対許容def;
#[path = "時間再構成/出現領域の許容def.rs"]
mod 出現領域の許容def;
#[path = "時間再構成/動きベクトルdef.rs"]
mod 動きベクトルdef;
#[path = "時間再構成/履歴の採否def.rs"]
mod 履歴の採否def;
#[path = "時間再構成/指数移動平均.rs"]
mod 指数移動平均;
#[path = "時間再構成/画素ごとの再構成.rs"]
mod 画素ごとの再構成;
#[path = "時間再構成/画素を単位とするずらしdef.rs"]
mod 画素を単位とするずらしdef;
#[path = "時間再構成/画素内ずらしの列.rs"]
mod 画素内ずらしの列;
#[path = "時間再構成/画面上の位置def.rs"]
mod 画面上の位置def;
#[path = "時間再構成/相対輝度def.rs"]
mod 相対輝度def;
#[path = "時間再構成/線形色def.rs"]
mod 線形色def;
#[path = "時間再構成/覆いの割合def.rs"]
mod 覆いの割合def;
#[path = "時間再構成/覆いの割合を持つ色の再構成.rs"]
mod 覆いの割合を持つ色の再構成;
#[path = "時間再構成/輝度で重み付けたブレンド.rs"]
mod 輝度で重み付けたブレンド;
#[path = "時間再構成/近傍の色の範囲def.rs"]
mod 近傍の色の範囲def;

#[cfg(test)]
#[path = "時間再構成/ブレンドtests.rs"]
mod ブレンドtests;
#[cfg(test)]
#[path = "時間再構成/値オブジェクトtests.rs"]
mod 値オブジェクトtests;
#[cfg(test)]
#[path = "時間再構成/再構成tests.rs"]
mod 再構成tests;
#[cfg(test)]
#[path = "時間再構成/出現領域の許容tests.rs"]
mod 出現領域の許容tests;
#[cfg(test)]
#[path = "時間再構成/動きベクトルtests.rs"]
mod 動きベクトルtests;
#[cfg(test)]
#[path = "時間再構成/履歴の採否tests.rs"]
mod 履歴の採否tests;
#[cfg(test)]
#[path = "時間再構成/画素内ずらしの列tests.rs"]
mod 画素内ずらしの列tests;
#[cfg(test)]
#[path = "時間再構成/範囲に収めるtests.rs"]
mod 範囲に収めるtests;
#[cfg(test)]
#[path = "時間再構成/覆いの割合の再構成tests.rs"]
mod 覆いの割合の再構成tests;
#[cfg(test)]
#[path = "時間再構成/輝度の重み付けtests.rs"]
mod 輝度の重み付けtests;

pub use error::時間再構成の計算Error;
pub use method::時間再構成方式;
pub use ずらしの列の添字def::ずらしの列の添字;
pub use ビュー空間の奥行きdef::ビュー空間の奥行き;
pub use 今のフレームの寄与率def::今のフレームの寄与率;
pub use 出現領域の相対許容def::出現領域の相対許容;
pub use 出現領域の許容def::出現領域の許容;
pub use 動きベクトルdef::動きベクトル;
pub use 履歴の採否def::{履歴の採否, 履歴を採るか出現領域の許容で判定する, 履歴を採るか判定する};
pub use 指数移動平均::try_指数移動平均で混ぜる;
pub use 画素ごとの再構成::try_一画素を再構成する;
pub use 画素を単位とするずらしdef::画素を単位とするずらし;
pub use 画素内ずらしの列::try_calc画素を単位とするずらし;
pub use 画面上の位置def::画面上の位置;
pub use 相対輝度def::{calc相対輝度, 相対輝度};
pub use 線形色def::線形色;
pub use 覆いの割合def::{覆いの割合, 近傍の覆いの割合の範囲};
pub use 覆いの割合を持つ色の再構成::{try_覆いの割合を持つ一画素を再構成する, 覆いの割合を持つ色, 覆いの割合を持つ近傍の範囲};
pub use 輝度で重み付けたブレンド::try_輝度で重み付けて混ぜる;
pub use 近傍の色の範囲def::近傍の色の範囲;
