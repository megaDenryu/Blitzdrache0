//! 道路の編集の画面: 道作成と道編集のモードの入力と、道路の帯と制御点の目印の重ね描きと、インスペクターの道路のパネルと棚の「道を引く」のカードを持つ。
//! 道路の値とコマンドはコアの `blitz_chunk_editing_core::道路` が持ち、ここはシーンビューの光線と画素と、パネルの選択をそれへ写す。
//! 帯と目印は描画束にせず、描画のたびに重ね描きの層へ三角形として渡す。道路を動かすたびに描画束を足し外しすると、レンダラーが資源の確保と解放と転送の完了待ちを起こすためである(判断20)。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「道路の約束」。

#[path = "道路の編集/つかんでいる道路点def.rs"]
mod つかんでいる道路点def;
#[path = "道路の編集/カーソルが指すものdef.rs"]
mod カーソルが指すものdef;
#[path = "道路の編集/前のクリックdef.rs"]
mod 前のクリックdef;
#[cfg(test)]
#[path = "道路の編集/動かした道路の帯tests.rs"]
mod 動かした道路の帯tests;
#[path = "道路の編集/押した場所def.rs"]
mod 押した場所def;
#[path = "道路の編集/映している道路def.rs"]
mod 映している道路def;
#[path = "道路の編集/編集中のチャンクの道路def.rs"]
mod 編集中のチャンクの道路def;
#[path = "道路の編集/道路ごとの帯def.rs"]
mod 道路ごとの帯def;
#[path = "道路の編集/道路のクリックdef.rs"]
mod 道路のクリックdef;
#[path = "道路の編集/道路のパネルが求める操作def.rs"]
mod 道路のパネルが求める操作def;
#[path = "道路の編集/道路のパネルの変更def.rs"]
mod 道路のパネルの変更def;
#[path = "道路の編集/道路のパネルdef.rs"]
mod 道路のパネルdef;
#[path = "道路の編集/道路のパネルの表示内容def.rs"]
mod 道路のパネルの表示内容def;
#[cfg(test)]
#[path = "道路の編集/道路のパネルtests.rs"]
mod 道路のパネルtests;
#[path = "道路の編集/道路のパネルの部品.rs"]
mod 道路のパネルの部品;
#[path = "道路の編集/道路の帯の三角形def.rs"]
mod 道路の帯の三角形def;
#[path = "道路の編集/道路の編集def.rs"]
mod 道路の編集def;
#[cfg(test)]
#[path = "道路の編集/道路の編集tests.rs"]
mod 道路の編集tests;
#[cfg(test)]
#[path = "道路の編集/道路の編集test準備.rs"]
mod 道路の編集test準備;
#[path = "道路の編集/道路の選択def.rs"]
mod 道路の選択def;
#[path = "道路の編集/道路を放した結果def.rs"]
mod 道路を放した結果def;
#[path = "道路の編集/道路を置くチャンクdef.rs"]
mod 道路を置くチャンクdef;
#[path = "道路の編集/道路点の目印def.rs"]
mod 道路点の目印def;

pub(crate) use つかんでいる道路点def::{つかんでいる道路点, 動かした道路点};
pub use カーソルが指すものdef::カーソルが指すもの;
pub(crate) use 押した場所def::クリックとみなす画素の数;
pub(crate) use 映している道路def::{映している道路, 目印の描画条件};
pub use 編集中のチャンクの道路def::編集中のチャンクの道路;
pub use 道路ごとの帯def::道路ごとの帯;
pub use 道路のクリックdef::クリックの回数;
pub use 道路のパネルが求める操作def::道路のパネルが求める操作;
pub use 道路のパネルの変更def::道路のパネルの変更;
pub use 道路のパネルdef::道路のパネル;
pub use 道路のパネルの表示内容def::道路のパネルの表示内容;
pub use 道路の帯の三角形def::道路の帯の三角形;
pub use 道路の編集def::道路の編集;
pub use 道路の選択def::{道路の選択, 道路点の指定};
pub use 道路を放した結果def::{編集中のチャンクの上でだけ操作できる, 道路を放したResult};
pub use 道路を置くチャンクdef::道路を置くチャンク;
pub use 道路点の目印def::{目印の見た目, 道路点の目印};
