//! @explain @contract blitz_collisionの回帰テスト。
//!
//! 変わらない境界として宣言したクレートの中の項目:
//! - `shape::外向きに丸めて狭める`の`to大きい側へ丸めた単精度`と`to小さい側へ丸めた単精度`: 結果が元の値を必ず挟む。

#[path = "テストツール/カプセルの掃引test準備.rs"]
pub(crate) mod カプセルの掃引test準備;
#[path = "テストツール/三角形のカプセルの掃引test準備.rs"]
pub(crate) mod 三角形のカプセルの掃引test準備;
#[path = "テストツール/三角形の幾何test準備.rs"]
pub(crate) mod 三角形の幾何test準備;
#[path = "テストツール/三角形の線分の問い合わせtest準備.rs"]
pub(crate) mod 三角形の線分の問い合わせtest準備;
#[path = "テストツール/三角形網test準備.rs"]
pub(crate) mod 三角形網test準備;
#[path = "テストツール/三角形網の問い合わせtest準備.rs"]
pub(crate) mod 三角形網の問い合わせtest準備;
#[path = "テストツール/三角形網の総当たりtest準備.rs"]
pub(crate) mod 三角形網の総当たりtest準備;
#[path = "テストツール/丸めの単位test準備.rs"]
pub(crate) mod 丸めの単位test準備;
#[path = "テストツール/仕様.rs"]
mod 仕様;
#[path = "テストツール/任意姿勢の直方体の外接する箱test準備.rs"]
pub(crate) mod 任意姿勢の直方体の外接する箱test準備;
#[path = "テストツール/動く形の対test準備.rs"]
pub(crate) mod 動く形の対test準備;
#[path = "テストツール/動く形の空間索引test準備.rs"]
pub(crate) mod 動く形の空間索引test準備;
#[path = "テストツール/動く形の見本test準備.rs"]
pub(crate) mod 動く形の見本test準備;
#[path = "テストツール/回転した共有辺test準備.rs"]
pub(crate) mod 回転した共有辺test準備;
#[path = "テストツール/回転済みの直方体への線分test準備.rs"]
pub(crate) mod 回転済みの直方体への線分test準備;
#[path = "テストツール/接触点集合の問い合わせtest準備.rs"]
pub(crate) mod 接触点集合の問い合わせtest準備;
#[path = "テストツール/擬似乱数test準備.rs"]
pub(crate) mod 擬似乱数test準備;
#[path = "テストツール/決定性.rs"]
mod 決定性;
#[path = "テストツール/法則.rs"]
mod 法則;
#[path = "テストツール/無作為の直方体test準備.rs"]
pub(crate) mod 無作為の直方体test準備;
#[path = "テストツール/直方体と三角形の答えtest準備.rs"]
pub(crate) mod 直方体と三角形の答えtest準備;
#[path = "テストツール/直方体どうしの答えtest準備.rs"]
pub(crate) mod 直方体どうしの答えtest準備;
#[path = "テストツール/直方体の詳細判定の問い合わせtest準備.rs"]
pub(crate) mod 直方体の詳細判定の問い合わせtest準備;
#[path = "テストツール/直方体の詳細判定の掃引test準備.rs"]
pub(crate) mod 直方体の詳細判定の掃引test準備;
#[path = "テストツール/直方体の辺の線分test準備.rs"]
pub(crate) mod 直方体の辺の線分test準備;
#[path = "テストツール/誤差の最大test準備.rs"]
pub(crate) mod 誤差の最大test準備;
#[path = "テストツール/軸平行の直方体test準備.rs"]
pub(crate) mod 軸平行の直方体test準備;
#[path = "テストツール/高さ場のカプセルの掃引の問い合わせtest準備.rs"]
pub(crate) mod 高さ場のカプセルの掃引の問い合わせtest準備;
#[path = "テストツール/高さ場の線分の問い合わせtest準備.rs"]
pub(crate) mod 高さ場の線分の問い合わせtest準備;
