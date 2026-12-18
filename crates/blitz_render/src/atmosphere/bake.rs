//! @explain @contract @purpose ベイク済み画像1枚を全テクセル走査して焼き上げる工程を所有するモジュール。担当するのは、テクセルの添字1組から値を求めることと、
//! 解像度ぶんを走査して行優先の列を返すことである。
//!
//! ここが焼く列は、GPUが焼いた画像を行優先で読み戻した列と一致する。この一致が読み戻し検査の前提であり、
//! 走査の順序を積分の中へ埋め込まずここへ集めるのは、期待値の列という1つの契約を1箇所に置くためである。
//! 1枚を焼くのに要る大気以外の条件(観測高度と太陽の向き)もこのモジュールが型として持つ。

pub(in crate::atmosphere) mod skyview_condition;
pub(in crate::atmosphere) mod skyview_lut;
#[path = "bake/多重散乱のベイク済み画像を焼く.rs"]
pub(in crate::atmosphere) mod 多重散乱のベイク済み画像を焼く;
#[path = "bake/空中遠近ボリュームを焼く.rs"]
pub(in crate::atmosphere) mod 空中遠近ボリュームを焼く;
#[path = "bake/空中遠近観測条件.rs"]
pub(in crate::atmosphere) mod 空中遠近観測条件;
#[path = "bake/透過率のベイク済み画像を焼く.rs"]
pub(in crate::atmosphere) mod 透過率のベイク済み画像を焼く;
#[path = "bake/遠方環境を焼く.rs"]
pub(in crate::atmosphere) mod 遠方環境を焼く;
