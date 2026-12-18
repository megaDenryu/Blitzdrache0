//! @explain @contract @purpose @see 大気の計算に現れる量そのものを所有するモジュール。担当するのは、単位と値域を型で固定した値オブジェクトの定義である。
//!
//! ここにある型はどれも「検証済みの数を1つ(または3つ)持つ」だけであり、大気の構造も積分の手順も知らない。
//! 量と、量を使う計算を同じ場所に置かないのは、量の不変条件(値域・有限性・単位)が計算の都合で緩められることを
//! 防ぐためである。生の`f32`をドメインAPIへ出さない規律の受け皿がこのモジュールである
//! (参照: `.claude/規約/コード/型と誤り.md` の「型安全性」の数学DDD)。

pub(in crate::atmosphere) mod asymmetry;
pub(in crate::atmosphere) mod skyview_rgb;
#[path = "quantity/位相関数値.rs"]
pub(in crate::atmosphere) mod 位相関数値;
#[path = "quantity/単位方向.rs"]
pub(crate) mod 単位方向;
#[path = "quantity/地表反射率rgb.rs"]
pub(in crate::atmosphere) mod 地表反射率rgb;
#[path = "quantity/多重散乱rgb.rs"]
pub(in crate::atmosphere) mod 多重散乱rgb;
#[path = "quantity/天空放射輝度rgb.rs"]
pub(in crate::atmosphere) mod 天空放射輝度rgb;
#[path = "quantity/天頂余弦.rs"]
pub(in crate::atmosphere) mod 天頂余弦;
#[path = "quantity/散乱角余弦.rs"]
pub(in crate::atmosphere) mod 散乱角余弦;
#[path = "quantity/方位余弦.rs"]
pub(in crate::atmosphere) mod 方位余弦;
#[path = "quantity/消散係数rgb.rs"]
pub(in crate::atmosphere) mod 消散係数rgb;
#[path = "quantity/減衰成分.rs"]
pub(in crate::atmosphere) mod 減衰成分;
#[path = "quantity/積分標本数.rs"]
pub(in crate::atmosphere) mod 積分標本数;
#[path = "quantity/空中遠近ボクセル値.rs"]
pub(in crate::atmosphere) mod 空中遠近ボクセル値;
#[path = "quantity/規格化密度.rs"]
pub(in crate::atmosphere) mod 規格化密度;
#[path = "quantity/透過率rgb.rs"]
pub(in crate::atmosphere) mod 透過率rgb;
