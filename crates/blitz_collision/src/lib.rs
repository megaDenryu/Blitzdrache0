//! @see @explain @contract @coupled 衝突数学層: 形状の表現・幾何問い合わせ・詳細衝突計算・形状内の空間探索の数学を持つ。
//! 返すのは幾何学的事実(当たったかどうか・距離・最近接点・接触位置・接触面法線・貫通量・初回接触時刻)までであり、
//! 地面か壁か・読み込み済みかという意味付けは持たない。
//!
//! 注意: このクレートは世界もチャンクもアセットもGPUも知らない。依存はblitz_mathとthiserrorだけであり、
//! それを機械で守るのは`cargo xtask conform`のクレート依存の白リストである。
//!
//! 参照: `_doc/設計/世界の形と衝突基盤.md`

#![forbid(unsafe_code)]

pub mod capsule;
pub mod continuous;
pub mod shape;
pub mod solver;
pub mod triangle;
#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;
#[path = "三角形網.rs"]
pub mod 三角形網;
#[path = "任意姿勢の直方体への詳細判定.rs"]
pub mod 任意姿勢の直方体への詳細判定;
#[path = "動く形の空間索引.rs"]
pub mod 動く形の空間索引;
#[path = "接触点集合.rs"]
pub mod 接触点集合;
#[path = "高さ場.rs"]
pub mod 高さ場;
