//! 自動露出: 明るさの圧縮の前のHDRカラーの輝度ヒストグラムから、露出の補正段を決める純関数の層。
//! 目盛・集計・導出・時間適応と語彙の数が多いため、クレートの平坦な再エクスポートへ混ぜずモジュールごと公開する。
//!
//! 放射輝度の問い合わせの外側にある(照明の供給ではなく画の完成の段である)。この層はGPUもフレームも実時間も
//! 知らず、同じ入力からは常に同じ出力を返す。集計・導出・時間適応を別の純関数に分けるのは、GPUのslang写しと
//! 段ごとに突き合わせるためである(`参照: _doc/設計/放射輝度問い合わせ階層.md`「IIb(自動露出)の設計」)。
//!
//! この層が外へ出す生の単精度は`境界の線形輝度`だけである。GPUの写しへ同じ列を渡すために、
//! コンポジションルートが読んでレンダラーへ運ぶ必要があるためである。目盛の定数と相対輝度の重みは
//! 外へ出さない(重みはslangの写しが自分の定数として持ち、値の一致は`cargo xtask conform`が見る)。

#[path = "自動露出/adaptation.rs"]
mod adaptation;
#[path = "自動露出/aggregation.rs"]
mod aggregation;
#[path = "自動露出/clamp.rs"]
mod clamp;
#[path = "自動露出/derivation.rs"]
mod derivation;
#[path = "自動露出/error.rs"]
mod error;
#[path = "自動露出/hdr画素.rs"]
mod hdr画素;
#[path = "自動露出/histogram.rs"]
mod histogram;
#[path = "自動露出/histogram_scale.rs"]
mod histogram_scale;
#[path = "自動露出/luminance.rs"]
mod luminance;
#[path = "自動露出/ヒストグラムの境界.rs"]
mod ヒストグラムの境界;
#[path = "自動露出/対数輝度def.rs"]
mod 対数輝度def;
#[path = "自動露出/最終補正段.rs"]
mod 最終補正段;
#[path = "自動露出/正の相対輝度def.rs"]
mod 正の相対輝度def;
#[path = "自動露出/添字の重み付き総和def.rs"]
mod 添字の重み付き総和def;
#[path = "自動露出/画素の割合def.rs"]
mod 画素の割合def;
#[path = "自動露出/画素件数def.rs"]
mod 画素件数def;
#[path = "自動露出/目標中間灰def.rs"]
mod 目標中間灰def;
#[path = "自動露出/補正段毎秒def.rs"]
mod 補正段毎秒def;
#[path = "自動露出/露出の導出結果def.rs"]
mod 露出の導出結果def;
#[path = "自動露出/露出の適応速度def.rs"]
mod 露出の適応速度def;
#[path = "自動露出/露出方式def.rs"]
mod 露出方式def;
#[path = "自動露出/露出適応状態def.rs"]
mod 露出適応状態def;

#[cfg(test)]
#[path = "自動露出/histogram_scale_tests.rs"]
mod histogram_scale_tests;
#[cfg(test)]
#[path = "自動露出/ヒストグラムtests.rs"]
mod ヒストグラムtests;
#[cfg(test)]
#[path = "自動露出/値オブジェクトtests.rs"]
mod 値オブジェクトtests;
#[cfg(test)]
#[path = "自動露出/探針の画素tests.rs"]
mod 探針の画素tests;
#[cfg(test)]
#[path = "自動露出/時間再構成との輝度の一致tests.rs"]
mod 時間再構成との輝度の一致tests;
#[cfg(test)]
#[path = "自動露出/時間適応tests.rs"]
mod 時間適応tests;
#[cfg(test)]
#[path = "自動露出/最終補正段tests.rs"]
mod 最終補正段tests;
#[cfg(test)]
#[path = "自動露出/目標補正段の導出tests.rs"]
mod 目標補正段の導出tests;
#[cfg(test)]
#[path = "自動露出/覆いの割合tests.rs"]
mod 覆いの割合tests;
#[cfg(test)]
#[path = "自動露出/露出の量tests.rs"]
mod 露出の量tests;

pub use adaptation::try_calc次の適応状態;
pub use aggregation::{画素列から集計する, 覆いのある画素列から集計する, 輝度列から集計する};
pub use clamp::自動補正段の上下限;
pub use derivation::try_calc目標補正段;
pub use error::自動露出の計算Error;
pub use hdr画素::{明るさの圧縮前のHDR画素, 明るさの圧縮前の相対輝度, 明るさの圧縮前の覆いの割合, 覆いの割合を持つHDR画素};
pub use histogram::輝度ヒストグラム;
pub use histogram_scale::{ビンの添字, ビン数, 全ビンの添字, 最後のビンの添字};
pub use luminance::{画素の区分を判定する, 輝度の区分, 輝度の区分を判定する};
pub use ヒストグラムの境界::{calcビンの添字, 境界の線形輝度};
pub use 対数輝度def::対数輝度;
pub use 最終補正段::try_最終補正段を合成する;
pub use 正の相対輝度def::正の相対輝度;
pub use 添字の重み付き総和def::添字の重み付き総和;
pub use 画素の割合def::画素の割合;
pub use 画素件数def::画素件数;
pub use 目標中間灰def::目標中間灰;
pub use 補正段毎秒def::補正段毎秒;
pub use 露出の導出結果def::露出の導出結果;
pub use 露出の適応速度def::露出の適応速度;
pub use 露出方式def::露出方式;
pub use 露出適応状態def::露出適応状態;
