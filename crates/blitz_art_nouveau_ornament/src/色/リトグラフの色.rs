//! ミュシャのリトグラフの刷りの色。モックの `植物/色.js` の表のコピーであり、器官の絵・茎の絵・場面の定義が共有する。
//! 宣言的なデータの表であり、1色につき1行を並べる。

use super::色;

/// 輪郭のインク。
pub const インク: 色 = 色::from16進(0x2d2217);
/// 細い筋に使う淡いインク。
pub const 淡いインク: 色 = 色::from16進(0x4a3927);
/// 茎の濃い色。
pub const 茎の濃色: 色 = 色::from16進(0x58683a);
/// 茎の中間の色。
pub const 茎の中間色: 色 = 色::from16進(0x798a52);
/// 茎の淡い色。
pub const 茎の淡色: 色 = 色::from16進(0x9aa86c);
/// 淡いセージ。
pub const 淡いセージ: 色 = 色::from16進(0x98a96c);
/// セージ。
pub const セージ: 色 = 色::from16進(0x7f9257);
/// 濃いセージ。
pub const 濃いセージ: 色 = 色::from16進(0x5f703e);
/// 黄土の金。
pub const 黄土の金: 色 = 色::from16進(0xc5a052);
/// 濃い黄土。
pub const 濃い黄土: 色 = 色::from16進(0x9e7834);
/// 百合の白。
pub const 百合の白: 色 = 色::from16進(0xfffdf7);
/// 百合のクリーム。
pub const 百合のクリーム: 色 = 色::from16進(0xf6eed9);
/// 百合の影。
pub const 百合の影: 色 = 色::from16進(0xdfd0ad);
/// 百合の喉。
pub const 百合の喉: 色 = 色::from16進(0xc99746);
/// 百合の蕾の緑。
pub const 百合の蕾の緑: 色 = 色::from16進(0xb5b884);
/// クローバーの小花。
pub const クローバーの小花: 色 = 色::from16進(0xd8dbb2);
/// 実の明るい色。
pub const 実の明色: 色 = 色::from16進(0xe07e52);
/// 実の中間の色。
pub const 実の中間色: 色 = 色::from16進(0xc25a37);
/// 実の暗い色。
pub const 実の暗色: 色 = 色::from16進(0x8c381f);
/// 実の光沢。
pub const 実の光沢: 色 = 色::from16進(0xf9e7ce);
