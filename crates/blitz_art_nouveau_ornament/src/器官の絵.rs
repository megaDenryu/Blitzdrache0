//! @explain @contract @see 器官の絵。1器官1モジュールの描き方(植物の核の器官の絵のトレイトの実装)と、種類ごとの定義の関数を持つ。
//!
//! 器官の絵は、付け根を原点・伸びる向きを x の正の向きとする局所の座標で、描く操作の列へ書く。置く変換は器官の絵の外が適用する。
//! 新しい種類は、このモジュールの下にファイルを足し、`mod` の宣言を1行足すだけで増える。
//! 参照: `_doc/設計/ミュシャ風の装飾/任務Aの設計.md` の節2と判断3・判断4。

#[path = "器官の絵/アイビー.rs"]
pub mod アイビー;
#[path = "器官の絵/アイリス.rs"]
pub mod アイリス;
#[path = "器官の絵/クローバー.rs"]
pub mod クローバー;
#[path = "器官の絵/ケシの花.rs"]
pub mod ケシの花;
#[path = "器官の絵/ケシの葉と実.rs"]
pub mod ケシの葉と実;
#[path = "器官の絵/シダ.rs"]
pub mod シダ;
#[path = "器官の絵/実の房.rs"]
pub mod 実の房;
#[path = "器官の絵/巻きひげ.rs"]
pub mod 巻きひげ;
#[path = "器官の絵/月桂樹.rs"]
pub mod 月桂樹;

#[path = "器官の絵/朝顔.rs"]
pub mod 朝顔;
#[path = "器官の絵/百合の花.rs"]
pub mod 百合の花;
#[path = "器官の絵/百合の葉と蕾.rs"]
pub mod 百合の葉と蕾;
#[path = "器官の絵/薔薇の花.rs"]
pub mod 薔薇の花;
#[path = "器官の絵/薔薇の葉と棘.rs"]
pub mod 薔薇の葉と棘;
#[path = "器官の絵/藤.rs"]
pub mod 藤;
#[path = "器官の絵/麦.rs"]
pub mod 麦;

#[path = "器官の絵/器官の寸法def.rs"]
mod 器官の寸法def;
#[path = "器官の絵/左右def.rs"]
mod 左右def;

pub use 器官の寸法def::器官の寸法;
pub use 左右def::左右;

#[path = "器官の絵/垂れ具合def.rs"]
mod 垂れ具合def;
pub use 垂れ具合def::垂れ具合;

use crate::植物::開き;

fn calc上限を掛けた開き(開き: 開き, 上限: Option<開き>) -> f64 {
    開き.値() * 上限.map_or(1.0, |上限| 上限.値())
}
