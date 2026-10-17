//! 配置情報: ゲーム世界に置く物の1件のデータ(建物・動物)が、どの種類でも約束する最小契約と、種類ごとの拡張の型の集まり。
//! 最小契約はトレイト `配置情報` と、`配置情報のTransform`・回転の型(`縦の軸まわりの回転`・`三次元の回転`)・大きさの型(`大きさを持たない`・`軸ごとの大きさ`)・`画面に出す名前` である。
//! 種類ごとの拡張はトレイト `配置情報置き場` が持ち、種類の一覧はマクロ `配置情報の種類の一覧!` が持つ。インスペクターの欄は、層3の欄の記述(`インスペクターの欄`)で返す。
//! 注意: トレイト `配置情報` はこのモジュールと同じ名前であり、クレートの根から再公開しない。使う側は `配置情報::配置情報` と書く。ほかの型はクレートの根から再公開する。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」。

#[path = "配置情報/三次元の回転def.rs"]
mod 三次元の回転def;
#[path = "配置情報/共有される配置情報の一覧の行listdef.rs"]
mod 共有される配置情報の一覧の行listdef;
#[path = "配置情報/固有の欄を持たないdef.rs"]
mod 固有の欄を持たないdef;
#[path = "配置情報/大きさを持たないdef.rs"]
mod 大きさを持たないdef;
#[path = "配置情報/座標軸def.rs"]
mod 座標軸def;
#[path = "配置情報/建物と動物の種類の一覧.rs"]
mod 建物と動物の種類の一覧;
#[path = "配置情報/欄の値の単位の値への変換def.rs"]
mod 欄の値の単位の値への変換def;
#[path = "配置情報/画面に出す名前def.rs"]
mod 画面に出す名前def;
#[path = "配置情報/縦の軸まわりの回転def.rs"]
mod 縦の軸まわりの回転def;
#[path = "配置情報/軸ごとの大きさdef.rs"]
mod 軸ごとの大きさdef;
#[path = "配置情報/選んでいる配置情報のtransformのマクロ.rs"]
mod 選んでいる配置情報のtransformのマクロ;
#[path = "配置情報/選んでいる配置情報のマクロ.rs"]
mod 選んでいる配置情報のマクロ;
#[path = "配置情報/配置情報def.rs"]
mod 配置情報def;
#[path = "配置情報/配置情報のtransformdef.rs"]
mod 配置情報のtransformdef;
#[path = "配置情報/配置情報のコマンドの生成errordef.rs"]
mod 配置情報のコマンドの生成errordef;
#[path = "配置情報/配置情報の一覧の行のマクロ.rs"]
mod 配置情報の一覧の行のマクロ;
#[path = "配置情報/配置情報の値の生成errordef.rs"]
mod 配置情報の値の生成errordef;
#[path = "配置情報/配置情報の回転def.rs"]
mod 配置情報の回転def;
#[path = "配置情報/配置情報の大きさdef.rs"]
mod 配置情報の大きさdef;
#[path = "配置情報/配置情報の既定の欄def.rs"]
mod 配置情報の既定の欄def;
#[path = "配置情報/配置情報の欄のマクロ.rs"]
mod 配置情報の欄のマクロ;
#[path = "配置情報/配置情報の欄の適用errordef.rs"]
mod 配置情報の欄の適用errordef;
#[path = "配置情報/配置情報の種類の一覧のマクロ.rs"]
mod 配置情報の種類の一覧のマクロ;
#[path = "配置情報/配置情報の種類の表示名def.rs"]
mod 配置情報の種類の表示名def;
#[path = "配置情報/配置情報置き場def.rs"]
mod 配置情報置き場def;
#[path = "配置情報/配置情報置き場の共通手順def.rs"]
mod 配置情報置き場の共通手順def;

#[cfg(test)]
#[path = "配置情報/名前とtransformの値tests.rs"]
mod 名前とtransformの値tests;
#[cfg(test)]
#[path = "配置情報/回転と大きさの値tests.rs"]
mod 回転と大きさの値tests;
#[cfg(test)]
#[path = "配置情報/試験用の木の配置情報置き場test準備.rs"]
pub(crate) mod 試験用の木の配置情報置き場test準備;
#[cfg(test)]
#[path = "配置情報/試験用の石の配置情報置き場test準備.rs"]
pub(crate) mod 試験用の石の配置情報置き場test準備;
#[cfg(test)]
#[path = "配置情報/試験用の種類の一覧test準備.rs"]
mod 試験用の種類の一覧test準備;
#[cfg(test)]
#[path = "配置情報/試験用の配置情報test準備.rs"]
mod 試験用の配置情報test準備;
#[cfg(test)]
#[path = "配置情報/配置情報の欄の変更のコマンドtests.rs"]
mod 配置情報の欄の変更のコマンドtests;
#[cfg(test)]
#[path = "配置情報/配置情報の欄の振り分けtests.rs"]
mod 配置情報の欄の振り分けtests;
#[cfg(test)]
#[path = "配置情報/配置情報の種類の一覧tests.rs"]
mod 配置情報の種類の一覧tests;

pub use 三次元の回転def::三次元の回転;
pub use 共有される配置情報の一覧の行listdef::共有される配置情報の一覧の行List;
pub use 固有の欄を持たないdef::固有の欄を持たない;
pub use 大きさを持たないdef::大きさを持たない;
pub use 座標軸def::座標軸;
pub use 建物と動物の種類の一覧::{選んでいる配置情報, 選んでいる配置情報のTransform, 配置情報の一覧の行, 配置情報の一覧の行List, 配置情報の固有の欄, 配置情報の欄};
pub use 画面に出す名前def::画面に出す名前;
pub use 縦の軸まわりの回転def::縦の軸まわりの回転;
pub use 軸ごとの大きさdef::軸ごとの大きさ;
pub use 配置情報def::配置情報;
pub use 配置情報のtransformdef::配置情報のTransform;
pub use 配置情報のコマンドの生成errordef::配置情報のコマンドの生成Error;
pub use 配置情報の値の生成errordef::配置情報の値の生成Error;
pub use 配置情報の回転def::配置情報の回転;
pub use 配置情報の大きさdef::配置情報の大きさ;
pub use 配置情報の既定の欄def::配置情報の既定の欄;
pub use 配置情報の欄の適用errordef::配置情報の欄の適用Error;
pub use 配置情報の種類の表示名def::配置情報の種類の表示名;
pub use 配置情報置き場def::配置情報置き場;
pub use 配置情報置き場の共通手順def::配置情報置き場の共通手順;
