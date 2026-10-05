//! 時間帯と大気の継続状態と、そのフレームの焼き上げ入力の組み立て。担当するのは「世界の空の宣言が決めた空と太陽の設定と
//! ゲーム時計から、そのフレームの天空状態と空入力とライティングを作り、大気と遠方環境を焼き直すかを判定し、提示へ到達した描画だけで
//! その判定を確定する」ことである。
//!
//! 天空の見え方は、起動時に決まる`天空の見え方の構成`、ゲームの時間で進む`天空の時刻と照明`、提示したときだけ確定する`焼き上げの判定`を私有のフィールドとして持つ。
//! このモジュールは構成と時刻と照明を外へ公開せず、焼き上げの判定には共有参照から読む記録と間引きの刻みの4つのメソッドだけを公開する。
//! このモジュールは、3つの記録の型・報告用の関連関数だけを持つ`遠方環境更新判定`・`太陽天頂区間の上書き`・`空の再現条件`・`自動露出の経過秒の作り方`も外へ公開する。
//! `blitz_app`の天空配線は起動引数から見え方を選び、共有層の天空の見え方に検収を足す。このモジュールは起動引数もゲームの世界実行も知らない。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断13」、`_doc/設計/空と時間帯と遠距離シャドウ.md`「段階導入」

mod aerial_distance_record;
mod aerial_frustum;
#[cfg(test)]
mod aerial_frustum_tests;
mod aerial_input;
mod atmosphere_input;
mod atmosphere_update;
#[cfg(test)]
mod atmosphere_update_tests;
#[cfg(test)]
mod bake_commit_tests;
mod clock;
mod distant_environment_input;
mod distant_environment_update;
#[cfg(test)]
mod distant_environment_update_tests;
mod interval_override;
mod reproduction_condition;
mod sky_input;
mod thinning;
#[cfg(test)]
mod thinning_commit_tests;
#[path = "time_of_day/大気の物理定数と散乱媒体の定義.rs"]
mod 大気の物理定数と散乱媒体の定義;
#[path = "time_of_day/天空からの焼き上げ入力の組み立て.rs"]
mod 天空からの焼き上げ入力の組み立て;
#[path = "time_of_day/天空の時刻と照明の定義.rs"]
mod 天空の時刻と照明の定義;
#[path = "time_of_day/天空の見え方の構成の定義.rs"]
mod 天空の見え方の構成の定義;
#[path = "time_of_day/太陽天頂区間の記録の定義.rs"]
mod 太陽天頂区間の記録の定義;
#[path = "time_of_day/時間帯と大気の定義.rs"]
mod 時間帯と大気の定義;
#[path = "time_of_day/焼き上げの判定の世代の定義.rs"]
mod 焼き上げの判定の世代の定義;
#[path = "time_of_day/焼き上げの判定の定義.rs"]
mod 焼き上げの判定の定義;
#[path = "time_of_day/焼き上げの判定の発行元の定義.rs"]
mod 焼き上げの判定の発行元の定義;
#[cfg(test)]
#[path = "time_of_day/焼き上げの判断の世代の試験.rs"]
mod 焼き上げの判断の世代の試験;
#[path = "time_of_day/焼き上げ入力の組の定義.rs"]
mod 焼き上げ入力の組の定義;
#[path = "time_of_day/確定を待つ焼き上げの判断の定義.rs"]
mod 確定を待つ焼き上げの判断の定義;
#[path = "time_of_day/確定を待つ遠方環境の判断の定義.rs"]
mod 確定を待つ遠方環境の判断の定義;
#[cfg(test)]
#[path = "time_of_day/空入力と再現条件の試験.rs"]
mod 空入力と再現条件の試験;
#[path = "time_of_day/自動露出の経過秒の作り方の定義.rs"]
mod 自動露出の経過秒の作り方の定義;
#[path = "time_of_day/自動露出の経過秒源の定義.rs"]
mod 自動露出の経過秒源の定義;
#[path = "time_of_day/遠方環境の鍵の記録の定義.rs"]
mod 遠方環境の鍵の記録の定義;

pub use aerial_distance_record::空中遠近の最遠距離の記録;
pub use distant_environment_update::遠方環境更新判定;
pub use interval_override::太陽天頂区間の上書き;
pub use reproduction_condition::空の再現条件;
pub use 太陽天頂区間の記録の定義::太陽天頂区間の記録;
pub use 焼き上げの判定の定義::焼き上げの判定;
pub use 自動露出の経過秒の作り方の定義::自動露出の経過秒の作り方;
pub use 遠方環境の鍵の記録の定義::遠方環境の鍵の記録;

pub(crate) use 天空の時刻と照明の定義::天空の時刻と照明;
pub(crate) use 天空の見え方の構成の定義::天空の見え方の構成;
pub(crate) use 焼き上げの判定の発行元の定義::焼き上げの判定の発行元;
pub(crate) use 焼き上げ入力の組の定義::焼き上げ入力の組;
pub(crate) use 確定を待つ焼き上げの判断の定義::確定を待つ焼き上げの判断;
pub(crate) use 自動露出の経過秒源の定義::自動露出の経過秒源;
