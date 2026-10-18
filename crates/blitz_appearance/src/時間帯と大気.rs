//! 時間帯と大気の継続状態と、そのフレームの焼き上げ入力の組み立て。担当するのは「世界の空の宣言が決めた空と太陽の設定と
//! ゲーム時計から、そのフレームの天空状態と空入力とライティングを作り、大気と遠方環境を焼き直すかを判定し、提示へ到達した描画だけで
//! その判定を確定する」ことである。
//!
//! 天空の見え方は、起動時に決まる`天空の見え方の構成`、ゲームの時間で進む`天空の時刻と照明`、提示したときだけ確定する`焼き上げの判定`を私有のフィールドとして持つ。
//! このモジュールは構成と時刻と照明を外へ公開せず、焼き上げの判定には共有参照から読む記録と間引きの刻みの4つのメソッドだけを公開する。
//! このモジュールは、3つの記録の型・報告用の関連関数だけを持つ`遠方環境更新判定`・`太陽天頂区間の上書き`・`空の再現条件`・`自動露出の経過秒の作り方`も外へ公開する。
//! `blitz_app`の天空配線は起動引数から見え方を選び、共有層の天空の見え方に検収を足す。このモジュールは起動引数もゲームの世界実行も知らない。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断13」、`_doc/設計/空と時間帯と遠距離シャドウ.md`「段階導入」

#[path = "時間帯と大気/aerial_distance_record.rs"]
mod aerial_distance_record;
#[path = "時間帯と大気/clock.rs"]
mod clock;
#[path = "時間帯と大気/thinning.rs"]
mod thinning;
#[path = "時間帯と大気/大気の物理定数と散乱媒体def.rs"]
mod 大気の物理定数と散乱媒体def;
#[path = "時間帯と大気/大気入力の材料def.rs"]
mod 大気入力の材料def;
#[path = "時間帯と大気/大気更新判定def.rs"]
mod 大気更新判定def;
#[cfg(test)]
#[path = "時間帯と大気/大気更新判定tests.rs"]
mod 大気更新判定tests;
#[path = "時間帯と大気/天空からの焼き上げ入力の組み立て.rs"]
mod 天空からの焼き上げ入力の組み立て;
#[path = "時間帯と大気/天空の時刻と照明def.rs"]
mod 天空の時刻と照明def;
#[path = "時間帯と大気/天空の見え方の構成def.rs"]
mod 天空の見え方の構成def;
#[path = "時間帯と大気/太陽天頂区間の上書きdef.rs"]
mod 太陽天頂区間の上書きdef;
#[path = "時間帯と大気/太陽天頂区間の記録def.rs"]
mod 太陽天頂区間の記録def;
#[path = "時間帯と大気/時間帯と大気def.rs"]
mod 時間帯と大気def;
#[path = "時間帯と大気/焼き上げの判定def.rs"]
mod 焼き上げの判定def;
#[path = "時間帯と大気/焼き上げの判定の世代def.rs"]
mod 焼き上げの判定の世代def;
#[path = "時間帯と大気/焼き上げの判定の発行元def.rs"]
mod 焼き上げの判定の発行元def;
#[cfg(test)]
#[path = "時間帯と大気/焼き上げの判断の世代tests.rs"]
mod 焼き上げの判断の世代tests;
#[path = "時間帯と大気/焼き上げ入力の組def.rs"]
mod 焼き上げ入力の組def;
#[cfg(test)]
#[path = "時間帯と大気/焼き直しの確定tests.rs"]
mod 焼き直しの確定tests;
#[path = "時間帯と大気/確定を待つ焼き上げの判断def.rs"]
mod 確定を待つ焼き上げの判断def;
#[path = "時間帯と大気/確定を待つ遠方環境の判断def.rs"]
mod 確定を待つ遠方環境の判断def;
#[path = "時間帯と大気/空の再現条件def.rs"]
mod 空の再現条件def;
#[path = "時間帯と大気/空中遠近の入力def.rs"]
mod 空中遠近の入力def;
#[path = "時間帯と大気/空中遠近を組む視点def.rs"]
mod 空中遠近を組む視点def;
#[path = "時間帯と大気/空中遠近更新判定def.rs"]
mod 空中遠近更新判定def;
#[cfg(test)]
#[path = "時間帯と大気/空中遠近更新判定tests.rs"]
mod 空中遠近更新判定tests;
#[cfg(test)]
#[path = "時間帯と大気/空入力と再現条件tests.rs"]
mod 空入力と再現条件tests;
#[path = "時間帯と大気/空入力の組み立て.rs"]
mod 空入力の組み立て;
#[path = "時間帯と大気/自動露出の経過秒の作り方def.rs"]
mod 自動露出の経過秒の作り方def;
#[path = "時間帯と大気/自動露出の経過秒源def.rs"]
mod 自動露出の経過秒源def;
#[path = "時間帯と大気/視錐台の向きと最遠距離def.rs"]
mod 視錐台の向きと最遠距離def;
#[cfg(test)]
#[path = "時間帯と大気/視錐台の向きと最遠距離tests.rs"]
mod 視錐台の向きと最遠距離tests;
#[path = "時間帯と大気/遠方環境の鍵の記録def.rs"]
mod 遠方環境の鍵の記録def;
#[path = "時間帯と大気/遠方環境入力の材料def.rs"]
mod 遠方環境入力の材料def;
#[path = "時間帯と大気/遠方環境更新判定def.rs"]
mod 遠方環境更新判定def;
#[cfg(test)]
#[path = "時間帯と大気/遠方環境更新判定tests.rs"]
mod 遠方環境更新判定tests;
#[cfg(test)]
#[path = "時間帯と大気/間引きの確定tests.rs"]
mod 間引きの確定tests;

pub use aerial_distance_record::空中遠近の最遠距離の記録;
pub use 太陽天頂区間の上書きdef::太陽天頂区間の上書き;
pub use 太陽天頂区間の記録def::太陽天頂区間の記録;
pub use 焼き上げの判定def::焼き上げの判定;
pub use 空の再現条件def::空の再現条件;
pub use 自動露出の経過秒の作り方def::自動露出の経過秒の作り方;
pub use 遠方環境の鍵の記録def::遠方環境の鍵の記録;
pub use 遠方環境更新判定def::遠方環境更新判定;

pub(crate) use 天空の時刻と照明def::天空の時刻と照明;
pub(crate) use 天空の見え方の構成def::天空の見え方の構成;
pub(crate) use 焼き上げの判定の発行元def::焼き上げの判定の発行元;
pub(crate) use 焼き上げ入力の組def::焼き上げ入力の組;
pub(crate) use 確定を待つ焼き上げの判断def::確定を待つ焼き上げの判断;
pub(crate) use 空中遠近を組む視点def::空中遠近を組む視点;
pub(crate) use 空中遠近更新判定def::空中遠近更新判定;
pub(crate) use 自動露出の経過秒源def::自動露出の経過秒源;
