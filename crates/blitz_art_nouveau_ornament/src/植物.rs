//! @explain @contract @see 植物の核。場面の定義(茎・器官・柄の先に器官を付けた茎・後から付ける部品)・器官の絵のトレイト・配置した茎と場面・揺れ・茎の絵・描く順を持つ。
//!
//! 植物の核は描く操作の列を知り、具体の器官の絵を知らない。器官の絵はトレイト越しにだけ呼ぶ。
//! 使い方は、場面の定義を書き、パネルの大きさで `配置した場面::try_from定義` へ渡し(大きさが変わったときだけ作り直す)、成長の割合と揺れを `calc姿の列` へ渡す。
//! 返った姿の列は描く順に並んでおり、茎の姿は `茎の姿::calc線` で毎回線の区間の列にして描き、器官の姿は `局所の絵を描く` で書いた局所の図形に `calc配置の変換` を適用して置く。
//! 参照: `_doc/設計/ミュシャ風の装飾/任務Aの設計.md` の節2と判断3・判断4・判断5。

#[path = "植物/付くものdef.rs"]
mod 付くものdef;
#[path = "植物/伸びの時間def.rs"]
mod 伸びの時間def;
#[path = "植物/共有される器官の絵def.rs"]
mod 共有される器官の絵def;
#[path = "植物/割合の点def.rs"]
mod 割合の点def;
#[path = "植物/器官の付き方def.rs"]
mod 器官の付き方def;
#[path = "植物/器官の姿def.rs"]
mod 器官の姿def;
#[path = "植物/器官の定義def.rs"]
mod 器官の定義def;
#[path = "植物/器官の番号def.rs"]
mod 器官の番号def;
#[path = "植物/器官の絵def.rs"]
mod 器官の絵def;
#[path = "植物/基準の長さdef.rs"]
mod 基準の長さdef;
#[path = "植物/基準の長さの決め方def.rs"]
mod 基準の長さの決め方def;
#[path = "植物/場面の定義def.rs"]
mod 場面の定義def;
#[path = "植物/場面の揺れdef.rs"]
mod 場面の揺れdef;
#[path = "植物/場面の配置error.rs"]
mod 場面の配置error;
#[path = "植物/姿を集める条件def.rs"]
mod 姿を集める条件def;
#[path = "植物/子の茎の出し方def.rs"]
mod 子の茎の出し方def;
#[path = "植物/子の茎の曲線.rs"]
mod 子の茎の曲線;
#[path = "植物/後から付ける部品def.rs"]
mod 後から付ける部品def;
#[path = "植物/成長の割合def.rs"]
mod 成長の割合def;
#[path = "植物/描くものの姿def.rs"]
mod 描くものの姿def;
#[path = "植物/揺れる曲線def.rs"]
mod 揺れる曲線def;
#[path = "植物/柄の先に器官を付けた茎.rs"]
mod 柄の先に器官を付けた茎;
#[path = "植物/根の形def.rs"]
mod 根の形def;
#[path = "植物/根の表def.rs"]
mod 根の表def;
#[path = "植物/線の区間def.rs"]
mod 線の区間def;
#[path = "植物/茎の名前def.rs"]
mod 茎の名前def;
#[path = "植物/茎の太さと色def.rs"]
mod 茎の太さと色def;
#[path = "植物/茎の姿def.rs"]
mod 茎の姿def;
#[path = "植物/茎の定義def.rs"]
mod 茎の定義def;
#[path = "植物/茎の筆def.rs"]
mod 茎の筆def;
#[path = "植物/茎の線def.rs"]
mod 茎の線def;
#[path = "植物/茎の配置def.rs"]
mod 茎の配置def;
#[path = "植物/親の曲線def.rs"]
mod 親の曲線def;
#[path = "植物/配置した器官def.rs"]
mod 配置した器官def;
#[path = "植物/配置した場面def.rs"]
mod 配置した場面def;
#[path = "植物/配置した茎def.rs"]
mod 配置した茎def;
#[path = "植物/配置の基準def.rs"]
mod 配置の基準def;
#[path = "植物/開きdef.rs"]
mod 開きdef;

pub use 付くものdef::{付くもの, 付ける器官, 付ける茎};
pub use 割合の点def::割合の点;
pub use 器官の付き方def::器官の付き方;
pub use 器官の姿def::器官の姿;
pub use 器官の定義def::器官の定義;
pub use 器官の番号def::器官の番号;
pub use 器官の絵def::{上向きの絵を回す角, 器官の絵};
pub use 基準の長さdef::基準の長さ;
pub use 基準の長さの決め方def::基準の長さの決め方;
pub use 場面の定義def::{場面の定義, 根の茎の定義};
pub use 場面の揺れdef::{場面の揺れ, 経過秒};
pub use 場面の配置error::場面の配置Error;
pub use 子の茎の出し方def::{子の茎の出し方, 終点を指す出し方, 長さと向きで指す出し方};
pub use 後から付ける部品def::{後から付ける中身, 後から付ける器官, 後から付ける茎, 後から付ける部品};
pub use 成長の割合def::{始まりの遅れ, 成長の割合};
pub use 描くものの姿def::描くものの姿;
pub use 柄の先に器官を付けた茎::柄の先に器官を付けた茎を作る;
pub use 根の形def::根の形;
pub use 線の区間def::線の区間;
pub use 茎の名前def::茎の名前;
pub use 茎の姿def::茎の姿;
pub use 茎の定義def::茎の定義;
pub use 茎の筆def::茎の筆;
pub use 茎の線def::茎の線;
pub use 配置した場面def::配置した場面;
pub use 配置の基準def::配置の基準;
pub use 開きdef::開き;

use 伸びの時間def::伸びの時間;
use 共有される器官の絵def::共有される器官の絵;
use 器官の番号def::器官の採番;
use 姿を集める条件def::姿を集める条件;
use 揺れる曲線def::揺れる曲線;
use 根の表def::根の表;
use 茎の太さと色def::茎の太さと色;
use 茎の配置def::茎の配置;
use 親の曲線def::親の曲線;
use 配置した器官def::配置した器官;
use 配置した茎def::配置した茎;
