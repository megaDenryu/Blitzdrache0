//! ゲームロジック層: 「キツネの場所巡り」と、目的地を持たず歩くだけのゲームの状態・進行・操作の意味付けだけを持つ。
//!
//! 注意: このクレートはwinitにもashにもblitz_renderにも依存しない。デバイスの入力の蓄積と確定はコンポジションルート(blitz_app)が行い、
//! ここが受け取るのは確定済みの操作入力だけである。参照: `_doc/設計/ゲーム制作アーキテクチャ.md`「判断3」。
//!
//! ゲームの実体の持ち方をエンジンが強制しないため、各ゲームは専用の状態型で持つ。参照: `_doc/設計/ゲーム制作アーキテクチャ.md`「判断2」。

#![forbid(unsafe_code)]

#[path = "キツネの場所巡りの道順.rs"]
mod キツネの場所巡りの道順;
#[path = "ゲームの状態.rs"]
mod ゲームの状態;
#[cfg(test)]
#[path = "ゲームの状態tests.rs"]
mod ゲームの状態tests;
#[path = "プレイヤー.rs"]
mod プレイヤー;
#[path = "世界の形.rs"]
mod 世界の形;
#[path = "位置と向き.rs"]
mod 位置と向き;
#[path = "到達の判定.rs"]
mod 到達の判定;
#[path = "前の描画.rs"]
mod 前の描画;
#[path = "前へ進む向き.rs"]
mod 前へ進む向き;
#[cfg(test)]
#[path = "前へ進む向きと移動tests.rs"]
mod 前へ進む向きと移動tests;
#[cfg(test)]
#[path = "半空間.rs"]
mod 半空間;
#[path = "向いている方位角.rs"]
mod 向いている方位角;
#[cfg(test)]
#[path = "向いている方位角tests.rs"]
mod 向いている方位角tests;
#[path = "完全性.rs"]
mod 完全性;
#[path = "巡りの進行.rs"]
mod 巡りの進行;
#[cfg(test)]
#[path = "巡りの進行tests.rs"]
mod 巡りの進行tests;
#[path = "巡る目的地.rs"]
mod 巡る目的地;
#[cfg(test)]
#[path = "復帰とズームtests.rs"]
mod 復帰とズームtests;
#[path = "掃引で動けた割合.rs"]
mod 掃引で動けた割合;
#[path = "掃引の答えの対.rs"]
mod 掃引の答えの対;
#[path = "接触.rs"]
mod 接触;
#[path = "操作意図.rs"]
mod 操作意図;
#[path = "操作意図の命令.rs"]
mod 操作意図の命令;
#[cfg(test)]
#[path = "操作意図tests.rs"]
mod 操作意図tests;
#[path = "操作軸.rs"]
mod 操作軸;
#[path = "最初に触れる面.rs"]
mod 最初に触れる面;
#[cfg(test)]
#[path = "検査用の世界.rs"]
mod 検査用の世界;
#[cfg(test)]
#[path = "検査用の世界tests.rs"]
mod 検査用の世界tests;
#[path = "歩くだけのゲーム.rs"]
mod 歩くだけのゲーム;
#[path = "水平面の向き.rs"]
mod 水平面の向き;
#[path = "確定済みの入力.rs"]
mod 確定済みの入力;
#[path = "移動.rs"]
mod 移動;
#[cfg(test)]
#[path = "移動と向きtests.rs"]
mod 移動と向きtests;
#[cfg(test)]
#[path = "稜線.rs"]
mod 稜線;
#[path = "胴体の形.rs"]
mod 胴体の形;
#[path = "表示距離.rs"]
mod 表示距離;
#[path = "足元の地面.rs"]
mod 足元の地面;
#[cfg(test)]
#[path = "足元の地面tests.rs"]
mod 足元の地面tests;
#[path = "進行段階.rs"]
mod 進行段階;
#[cfg(test)]
#[path = "進行段階の状態遷移tests.rs"]
mod 進行段階の状態遷移tests;
#[path = "道順.rs"]
mod 道順;
#[path = "遮蔽と復帰.rs"]
mod 遮蔽と復帰;
#[path = "遮蔽の入力.rs"]
mod 遮蔽の入力;
#[path = "遮蔽の判定の選択肢.rs"]
mod 遮蔽の判定の選択肢;
#[cfg(test)]
#[path = "遮蔽tests.rs"]
mod 遮蔽tests;
#[cfg(test)]
#[path = "遮蔽の試験の構図.rs"]
mod 遮蔽の試験の構図;

pub use キツネの場所巡りの道順::キツネの場所巡りの道順を作る;
pub use ゲームの状態::場所巡りのゲームの状態;
pub use プレイヤー::プレイヤーの状態;
pub use 世界の形::世界の形を尋ねる口;
pub use 位置と向き::プレイヤーの位置と向き;
pub use 前の描画::前の描画の表示距離;
pub use 前へ進む向き::前へ進む向きの方位角;
pub use 向いている方位角::動く個体が向いている方位角;
pub use 完全性::掃引の完全性;
pub use 巡りの進行::場所巡りの進行;
pub use 巡る目的地::目的地;
pub use 掃引で動けた割合::{動けた割合, 動けた割合の生成Error};
pub use 掃引の答えの対::掃引の答え;
pub use 接触::掃引の接触;
pub use 操作意図::ゲームの操作意図;
pub use 操作意図の命令::{ジャンプCommand, 前後左右の操作量, 水平移動Command, 胴体の移動Commands, 進行Command};
pub use 操作軸::操作軸の倒し量;
pub use 最初に触れる面::掃引が最初に触れる面;
pub use 歩くだけのゲーム::歩くだけのゲームの状態;
pub use 水平面の向き::水平面の単位ベクトル;
pub use 確定済みの入力::{押した瞬間の操作の入力, 押しっぱなし操作入力, 確定済みの操作入力};
pub use 移動::{
    世界の軸で見た倒し量, 問い合わせ件数, 接地の規則, 接触余白, 段差の持ち上げの規則, 水平の速度, 移動の観測結果, 移動状態, 胴体の移動, 胴体の移動の状態遷移Parameter, 胴体の移動の結果, 胴体の速度, 落下とジャンプの規則, 速さの規則
};
pub use 胴体の形::胴体カプセル;
pub use 表示距離::表示距離の決定;
pub use 足元の地面::足元の地面の高さ;
pub use 進行段階::{ゲームの進行段階, 終了確認から戻る段階};
pub use 道順::場所巡りの道順;
pub use 遮蔽と復帰::カメラの遮蔽と復帰;
pub use 遮蔽の入力::遮蔽の判定Parameter;
pub use 遮蔽の判定の選択肢::遮蔽の判定;
