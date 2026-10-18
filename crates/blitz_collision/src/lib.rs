//! 衝突数学層: 形状の表現・幾何問い合わせ・詳細衝突計算・形状内の空間探索の数学を持つ。
//! 返すのは幾何学的事実(当たったかどうか・距離・最近接点・接触位置・接触面法線・貫通量・初回接触時刻)までであり、
//! 地面か壁か・読み込み済みかという意味付けは持たない。
//!
//! 注意: このクレートは世界もチャンクもアセットもGPUも知らない。依存はblitz_mathとthiserrorだけであり、
//! それを機械で守るのは`cargo xtask conform`のクレート依存の白リストである。
//!
//! 公開面には説明の注釈を網羅し、`#![warn(missing_docs)]`と`clippy -D warnings`でそれを機械に守らせる。
//! 内部だけの項目には説明の注釈を付けず、普通のコメントで書く。公開する列挙の選択肢にも1行の説明の注釈を書く。
//! Rustは説明の注釈を宣言の前にしか置けないため、宣言の並びの検査が`///`の1行を例外として認める。
//! 参照: `_doc/設計/世界の形と衝突基盤.md`

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod capsule;
pub mod continuous;
pub mod shape;
pub mod solver;
pub mod triangle;
#[path = "三角形網.rs"]
pub mod 三角形網;
#[path = "任意姿勢の直方体への詳細判定.rs"]
pub mod 任意姿勢の直方体への詳細判定;
#[path = "動く形の空間索引.rs"]
pub mod 動く形の空間索引;
#[path = "接触点集合.rs"]
pub mod 接触点集合;
#[cfg(test)]
#[path = "擬似乱数test準備.rs"]
mod 擬似乱数test準備;
#[path = "高さ場.rs"]
pub mod 高さ場;
#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;
